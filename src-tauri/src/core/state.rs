use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::core::error::{AppError, AppResult};
use crate::domains::ai::service::AiStore;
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
    ai: RwLock<AiStore>,
    lpr_active: AtomicBool,
    lpr_active_file_id: Mutex<Option<String>>,
    ai_active: AtomicBool,
    ai_cancel: AtomicBool,
    ai_active_file_id: Mutex<Option<String>>,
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

    pub fn try_begin_lpr(&self, file_id: &str) -> AppResult<()> {
        if self
            .lpr_active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(AppError::InvalidOperation(
                "An LPR task is already running".to_string(),
            ));
        }
        if let Ok(mut guard) = self.lpr_active_file_id.lock() {
            *guard = Some(file_id.to_string());
        }
        Ok(())
    }

    pub fn cancel_lpr_if_file(&self, file_id: &str) {
        let matches = self
            .lpr_active_file_id
            .lock()
            .ok()
            .is_some_and(|g| g.as_deref() == Some(file_id));
        if matches {
            self.lpr_worker.cancel_active();
        }
    }

    pub fn finish_lpr(&self) {
        if let Ok(mut guard) = self.lpr_active_file_id.lock() {
            *guard = None;
        }
        self.lpr_active.store(false, Ordering::SeqCst);
    }

    pub fn read_ai(&self) -> AppResult<RwLockReadGuard<'_, AiStore>> {
        self.ai
            .read()
            .map_err(|_| AppError::Internal("AI state lock poisoned".to_string()))
    }

    pub fn write_ai(&self) -> AppResult<RwLockWriteGuard<'_, AiStore>> {
        self.ai
            .write()
            .map_err(|_| AppError::Internal("AI state lock poisoned".to_string()))
    }

    pub fn try_begin_ai(&self, file_id: &str) -> AppResult<()> {
        if self
            .ai_active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(AppError::InvalidOperation(
                "An AI evidence task is already running".to_string(),
            ));
        }
        self.ai_cancel.store(false, Ordering::SeqCst);
        if let Ok(mut guard) = self.ai_active_file_id.lock() {
            *guard = Some(file_id.to_string());
        }
        Ok(())
    }

    pub fn ai_cancel_flag(&self) -> &AtomicBool {
        &self.ai_cancel
    }

    pub fn cancel_ai_if_file(&self, file_id: &str) {
        let matches = self
            .ai_active_file_id
            .lock()
            .ok()
            .is_some_and(|g| g.as_deref() == Some(file_id));
        if matches {
            self.ai_cancel.store(true, Ordering::SeqCst);
            self.lpr_worker.cancel_active();
        }
    }

    pub fn finish_ai(&self) {
        if let Ok(mut guard) = self.ai_active_file_id.lock() {
            *guard = None;
        }
        self.ai_active.store(false, Ordering::SeqCst);
    }
}
