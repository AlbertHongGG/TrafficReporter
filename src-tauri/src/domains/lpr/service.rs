use std::collections::HashMap;

use crate::domains::lpr::model::{
    LprCandidate, LprEvidenceItem, LprSessionSnapshot, LprTarget, LprTrackBox,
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
        Self::remove_target_files(&session.targets);
        session.targets = targets;
        session.selected_target_id = session.targets.first().map(|t| t.id.clone());
        // Entering a new target context clears previous plate results to avoid mismatch
        Self::clear_results(session);
        session.clone()
    }

    pub fn select_target(&mut self, file_id: &str, target_id: Option<String>) -> LprSessionSnapshot {
        let session = self.ensure_session(file_id);
        let exists = target_id
            .as_ref()
            .is_some_and(|tid| session.targets.iter().any(|t| &t.id == tid));
        let next_id = if exists { target_id } else { None };
        if session.selected_target_id != next_id {
            session.selected_target_id = next_id;
            Self::clear_results(session);
        }
        session.clone()
    }

    pub fn apply_analysis(
        &mut self,
        file_id: &str,
        analyzed_target_id: Option<&str>,
        best_plate: Option<String>,
        confidence: u32,
        candidates: Vec<LprCandidate>,
        evidence: Vec<LprEvidenceItem>,
        updated_track: Vec<LprTrackBox>,
    ) -> LprSessionSnapshot {
        let session = self.ensure_session(file_id);
        Self::remove_evidence_files(&session.evidence);
        session.selected_plate = best_plate;
        session.confidence = confidence;
        session.candidates = candidates;
        session.evidence = evidence;

        // Preserve existing targets list; update only the tracked target's trajectory in-place
        if !updated_track.is_empty() {
            if let Some(tid) = analyzed_target_id {
                if let Some(target) = session.targets.iter_mut().find(|t| t.id == tid) {
                    target.track = updated_track;
                }
            }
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
        if let Some(old) = self.sessions.remove(file_id) {
            Self::remove_target_files(&old.targets);
            Self::remove_evidence_files(&old.evidence);
        }
        self.snapshot_for(Some(file_id))
    }

    pub fn remove_file(&mut self, file_id: &str) -> LprSessionSnapshot {
        self.reset_file(file_id)
    }

    fn clear_results(session: &mut LprSessionSnapshot) {
        Self::remove_evidence_files(&session.evidence);
        session.selected_plate = None;
        session.confidence = 0;
        session.candidates.clear();
        session.evidence.clear();
    }

    fn remove_target_files(targets: &[LprTarget]) {
        for t in targets {
            if let Some(path) = t.thumbnail_path.as_deref() {
                let _ = std::fs::remove_file(path);
            }
        }
    }

    fn remove_evidence_files(evidence: &[LprEvidenceItem]) {
        for ev in evidence {
            if !ev.image_path.is_empty() {
                let _ = std::fs::remove_file(&ev.image_path);
            }
        }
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

    fn sample_target(id: &str, label: &str) -> LprTarget {
        LprTarget {
            id: id.into(),
            label: label.into(),
            confidence: 92,
            timestamp_ms: 700,
            box_rect: LprNormalizedBox {
                x: 0.1,
                y: 0.2,
                width: 0.3,
                height: 0.4,
            },
            thumbnail_path: None,
            track: vec![],
        }
    }

    #[test]
    fn switching_target_clears_stale_plate_and_range_preserves_targets() {
        let mut store = LprStore::default();
        let snap = store.set_targets(
            "f1",
            vec![sample_target("t1", "#1 Car"), sample_target("t3", "#3 Car")],
        );
        assert_eq!(snap.selected_target_id.as_deref(), Some("t1"));

        let snap = store.select_target("f1", Some("t3".into()));
        assert_eq!(snap.selected_target_id.as_deref(), Some("t3"));

        let track = vec![LprTrackBox {
            timestamp_ms: 400,
            box_rect: LprNormalizedBox {
                x: 0.2,
                y: 0.2,
                width: 0.3,
                height: 0.4,
            },
        }];
        let snap = store.apply_analysis(
            "f1",
            Some("t3"),
            Some("BMY-9591".into()),
            94,
            vec![LprCandidate {
                plate: "BMY-9591".into(),
                confidence: 94,
                support_count: 4,
            }],
            vec![],
            track,
        );
        // Targets list and selection are preserved; t3's track is updated in-place
        assert_eq!(snap.targets.len(), 2);
        assert_eq!(snap.selected_target_id.as_deref(), Some("t3"));
        assert_eq!(snap.targets[1].track.len(), 1);
        assert_eq!(snap.selected_plate.as_deref(), Some("BMY-9591"));

        // Switching back to t1 clears previous t3 plate results
        let snap = store.select_target("f1", Some("t1".into()));
        assert_eq!(snap.selected_plate, None);
        assert!(snap.candidates.is_empty());
    }

    #[test]
    fn select_candidate_updates_hero_plate() {
        let mut store = LprStore::default();
        store.apply_analysis(
            "f1",
            None,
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
            vec![],
        );

        let updated = store.select_candidate("f1", "AMK-0528");
        assert_eq!(updated.selected_plate.as_deref(), Some("AMK-0528"));
        assert_eq!(updated.confidence, 78);
    }
}
