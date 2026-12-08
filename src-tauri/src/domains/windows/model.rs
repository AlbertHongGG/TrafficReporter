use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ConsoleWindowKind {
    Export,
}

impl ConsoleWindowKind {
    pub const ALL: &'static [ConsoleWindowKind] = &[ConsoleWindowKind::Export];

    pub fn label(self) -> &'static str {
        match self {
            ConsoleWindowKind::Export => "export",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ConsoleWindowKind::Export => "Export Console",
        }
    }

    pub fn url(self) -> &'static str {
        match self {
            ConsoleWindowKind::Export => "index.html?window=export",
        }
    }

    pub fn default_size(self) -> (f64, f64) {
        match self {
            ConsoleWindowKind::Export => (520.0, 600.0),
        }
    }

    pub fn min_size(self) -> (f64, f64) {
        match self {
            ConsoleWindowKind::Export => (460.0, 540.0),
        }
    }
}
