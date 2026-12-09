use std::collections::HashMap;

use crate::domains::ai::model::{AiSessionSnapshot, AiViolationEvent};

#[derive(Default)]
pub struct AiStore {
    sessions: HashMap<String, AiSessionSnapshot>,
}

impl AiStore {
    pub fn snapshot_for(&self, file_id: Option<&str>) -> AiSessionSnapshot {
        let Some(fid) = file_id else {
            return AiSessionSnapshot::default();
        };
        self.sessions.get(fid).cloned().unwrap_or_else(|| AiSessionSnapshot {
            file_id: Some(fid.to_string()),
            ..Default::default()
        })
    }

    pub fn apply_result(
        &mut self,
        file_id: &str,
        prompt: String,
        target_label: Option<String>,
        target_plate: Option<String>,
        presence_start_ms: u32,
        presence_end_ms: u32,
        violations: Vec<AiViolationEvent>,
    ) -> AiSessionSnapshot {
        let session = self.ensure_session(file_id);
        Self::remove_keyframe_files(&session.violations);

        session.prompt = prompt;
        session.target_label = target_label;
        session.target_plate = target_plate;
        session.presence_start_ms = Some(presence_start_ms);
        session.presence_end_ms = Some(presence_end_ms);
        session.selected_violation_id = violations.first().map(|v| v.id.clone());
        session.violations = violations;
        session.clone()
    }

    pub fn select_violation(&mut self, file_id: &str, violation_id: &str) -> AiSessionSnapshot {
        let session = self.ensure_session(file_id);
        if session.violations.iter().any(|v| v.id == violation_id) {
            session.selected_violation_id = Some(violation_id.to_string());
        }
        session.clone()
    }

    pub fn reset_file(&mut self, file_id: &str) -> AiSessionSnapshot {
        if let Some(old) = self.sessions.remove(file_id) {
            Self::remove_keyframe_files(&old.violations);
        }
        self.snapshot_for(Some(file_id))
    }

    pub fn remove_file(&mut self, file_id: &str) -> AiSessionSnapshot {
        self.reset_file(file_id)
    }

    fn remove_keyframe_files(violations: &[AiViolationEvent]) {
        for v in violations {
            for kf in &v.keyframes {
                if !kf.image_path.is_empty() {
                    let _ = std::fs::remove_file(&kf.image_path);
                }
            }
        }
    }

    fn ensure_session(&mut self, file_id: &str) -> &mut AiSessionSnapshot {
        self.sessions
            .entry(file_id.to_string())
            .or_insert_with(|| AiSessionSnapshot {
                file_id: Some(file_id.to_string()),
                ..Default::default()
            })
    }
}
