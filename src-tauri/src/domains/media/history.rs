use crate::domains::media::model::{RoiMarker, TimelineClip};

pub const MAX_HISTORY_STEPS: usize = 50;

#[derive(Debug, Clone, PartialEq)]
pub struct EditState {
    pub clips: Vec<TimelineClip>,
    pub selected_clip_ids: Vec<String>,
    pub markers: Vec<RoiMarker>,
}

#[derive(Debug, Default)]
pub struct EditHistory {
    undo_stack: Vec<EditState>,
    redo_stack: Vec<EditState>,
}

impl EditHistory {
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn push_undo(&mut self, state: EditState) {
        if self.undo_stack.len() >= MAX_HISTORY_STEPS {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(state);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: EditState) -> Option<EditState> {
        let prev = self.undo_stack.pop()?;
        if self.redo_stack.len() >= MAX_HISTORY_STEPS {
            self.redo_stack.remove(0);
        }
        self.redo_stack.push(current);
        Some(prev)
    }

    pub fn redo(&mut self, current: EditState) -> Option<EditState> {
        let next = self.redo_stack.pop()?;
        if self.undo_stack.len() >= MAX_HISTORY_STEPS {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(current);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_clip(id: &str) -> EditState {
        EditState {
            clips: vec![TimelineClip {
                id: id.to_string(),
                start_ms: 0,
                in_point_ms: 0,
                out_point_ms: 1000,
                muted: false,
            }],
            selected_clip_ids: vec![id.to_string()],
            markers: Vec::new(),
        }
    }

    #[test]
    fn undo_redo_and_clear_redo_on_new_edit() {
        let mut hist = EditHistory::default();
        hist.push_undo(state_with_clip("s1"));
        hist.push_undo(state_with_clip("s2"));

        let prev = hist.undo(state_with_clip("s3")).unwrap();
        assert_eq!(prev.clips[0].id, "s2");
        assert!(hist.can_redo());

        let redone = hist.redo(prev).unwrap();
        assert_eq!(redone.clips[0].id, "s3");
        assert!(!hist.can_redo());

        let prev2 = hist.undo(redone).unwrap();
        assert!(hist.can_redo());
        hist.push_undo(prev2);
        assert!(!hist.can_redo());
    }

    #[test]
    fn caps_history_at_max_steps() {
        let mut hist = EditHistory::default();
        for i in 0..(MAX_HISTORY_STEPS + 10) {
            hist.push_undo(state_with_clip(&format!("s{i}")));
        }
        assert_eq!(hist.undo_stack.len(), MAX_HISTORY_STEPS);
        assert_eq!(hist.undo_stack[0].clips[0].id, "s10");
    }
}
