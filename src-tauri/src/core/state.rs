use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::core::error::{AppError, AppResult};
use crate::domains::lpr::service::LprStore;
use crate::domains::lpr::worker::LprWorkerManager;
use crate::domains::media::service::MediaStore;

#[derive(Default)]
pub struct ExportTaskControl {
    active: AtomicBool,
    cancelled: AtomicBool,
    child_pid: Mutex<Option<u32>>,
}

impl ExportTaskControl {
    pub fn try_begin(&self) -> AppResult<()> {
        if self
            .active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(AppError::InvalidOperation(
                "An export task is already running".to_string(),
            ));
        }
        self.cancelled.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn finish(&self) {
        if let Ok(mut pid) = self.child_pid.lock() {
            *pid = None;
        }
        self.active.store(false, Ordering::SeqCst);
    }

    pub fn set_child_pid(&self, pid: Option<u32>) {
        if let Ok(mut guard) = self.child_pid.lock() {
            *guard = pid;
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    pub fn request_cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Ok(guard) = self.child_pid.lock() {
            if let Some(pid) = *guard {
                let mut cmd = std::process::Command::new("taskkill");
                crate::core::process::apply_no_window(&mut cmd);
                cmd.args(["/PID", &pid.to_string(), "/T", "/F"]);
                let _ = cmd.output();
            }
        }
    }
}

/// Central application state owned by Rust (Single Source of Truth).
#[derive(Default)]
pub struct AppState {
    media: RwLock<MediaStore>,
    lpr: RwLock<LprStore>,
    lpr_active: AtomicBool,
    pub lpr_worker: Arc<LprWorkerManager>,
    pub export_control: ExportTaskControl,
    pub window_open_lock: tokio::sync::Mutex<()>,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read_media(&self) -> AppResult<RwLockReadGuard<'_, MediaStore>> {
        self.media
            .read()
            .map_err(|_| AppError::Internal("Media state lock poisoned".to_string()))
    }

    pub fn write_media(&self) -> AppResult<RwLockWriteGuard<'_, MediaStore>> {
        self.media
            .write()
            .map_err(|_| AppError::Internal("Media state lock poisoned".to_string()))
    }

    pub fn read_lpr(&self) -> AppResult<RwLockReadGuard<'_, LprStore>> {
        self.lpr
            .read()
            .map_err(|_| AppError::Internal("LPR state lock poisoned".to_string()))
    }

    pub fn write_lpr(&self) -> AppResult<RwLockWriteGuard<'_, LprStore>> {
        self.lpr
            .write()
            .map_err(|_| AppError::Internal("LPR state lock poisoned".to_string()))
    }

    pub fn try_begin_lpr(&self) -> AppResult<()> {
        if self
            .lpr_active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(AppError::InvalidOperation(
                "An LPR task is already running".to_string(),
            ));
        }
        Ok(())
    }

    pub fn finish_lpr(&self) {
        self.lpr_active.store(false, Ordering::SeqCst);
    }
}
