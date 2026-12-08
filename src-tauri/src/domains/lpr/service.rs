use std::collections::HashMap;

use crate::domains::lpr::model::{
    LprCandidate, LprEvidenceItem, LprSessionSnapshot, LprTarget,
};

#[derive(Default)]
pub struct LprStore {
    sessions: HashMap<String, LprSessionSnapshot>,
}

impl LprStore {
    pub fn snapshot_for(&self, file_id: Option<&str>) -> LprSessionSnapshot {
        let Some(fid) = file_id else {
            return LprSessionSnapshot::default();
        };
        self.sessions.get(fid).cloned().unwrap_or_else(|| LprSessionSnapshot {
            file_id: Some(fid.to_string()),
            ..Default::default()
        })
    }

    pub fn set_targets(&mut self, file_id: &str, targets: Vec<LprTarget>) -> LprSessionSnapshot {
        let session = self.ensure_session(file_id);
        session.targets = targets;
        session.selected_target_id = session.targets.first().map(|t| t.id.clone());
        session.clone()
    }

    pub fn select_target(&mut self, file_id: &str, target_id: Option<String>) -> LprSessionSnapshot {
        let session = self.ensure_session(file_id);
        let exists = target_id
            .as_ref()
            .is_some_and(|tid| session.targets.iter().any(|t| &t.id == tid));
        session.selected_target_id = if exists { target_id } else { None };
        session.clone()
    }

    pub fn apply_analysis(
        &mut self,
        file_id: &str,
        best_plate: Option<String>,
        confidence: u32,
        candidates: Vec<LprCandidate>,
        evidence: Vec<LprEvidenceItem>,
        targets: Vec<LprTarget>,
    ) -> LprSessionSnapshot {
        let session = self.ensure_session(file_id);
        session.selected_plate = best_plate;
        session.confidence = confidence;
        session.candidates = candidates;
        session.evidence = evidence;
        if !targets.is_empty() {
            session.targets = targets;
            session.selected_target_id = session.targets.first().map(|t| t.id.clone());
        }
        session.clone()
    }

    pub fn select_candidate(&mut self, file_id: &str, plate: &str) -> LprSessionSnapshot {
        let session = self.ensure_session(file_id);
        if let Some(found) = session.candidates.iter().find(|c| c.plate == plate) {
            session.selected_plate = Some(found.plate.clone());
            session.confidence = found.confidence;
        }
        session.clone()
    }

    pub fn reset_file(&mut self, file_id: &str) -> LprSessionSnapshot {
        self.sessions.remove(file_id);
        self.snapshot_for(Some(file_id))
    }

    pub fn remove_file(&mut self, file_id: &str) {
        self.sessions.remove(file_id);
    }

    fn ensure_session(&mut self, file_id: &str) -> &mut LprSessionSnapshot {
        self.sessions
            .entry(file_id.to_string())
            .or_insert_with(|| LprSessionSnapshot {
                file_id: Some(file_id.to_string()),
                ..Default::default()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::lpr::model::LprNormalizedBox;

    #[test]
    fn select_candidate_updates_hero_plate() {
        let mut store = LprStore::default();
        let snap = store.apply_analysis(
            "f1",
            Some("AMK-0522".into()),
            92,
            vec![
                LprCandidate {
                    plate: "AMK-0522".into(),
                    confidence: 92,
                    support_count: 5,
                },
                LprCandidate {
                    plate: "AMK-0528".into(),
                    confidence: 78,
                    support_count: 2,
                },
            ],
            vec![],
            vec![LprTarget {
                id: "t1".into(),
                label: "#1 Car".into(),
                confidence: 95,
                timestamp_ms: 1000,
                box_rect: LprNormalizedBox {
                    x: 0.1,
                    y: 0.2,
                    width: 0.3,
                    height: 0.4,
                },
                thumbnail_path: None,
                track: vec![],
            }],
        );
        assert_eq!(snap.selected_plate.as_deref(), Some("AMK-0522"));

        let updated = store.select_candidate("f1", "AMK-0528");
        assert_eq!(updated.selected_plate.as_deref(), Some("AMK-0528"));
        assert_eq!(updated.confidence, 78);
    }
}
