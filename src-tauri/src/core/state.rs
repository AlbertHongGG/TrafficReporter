use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::core::error::{AppError, AppResult};
use crate::domains::media::service::MediaStore;

/// Central application state owned by Rust (Single Source of Truth).
#[derive(Default)]
pub struct AppState {
    media: RwLock<MediaStore>,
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
}
