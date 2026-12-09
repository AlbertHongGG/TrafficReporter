use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ConsoleWindowKind {
    Export,
    Plate,
    Ai,
}

impl ConsoleWindowKind {
    pub const ALL: &'static [ConsoleWindowKind] = &[
        ConsoleWindowKind::Export,
        ConsoleWindowKind::Plate,
        ConsoleWindowKind::Ai,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ConsoleWindowKind::Export => "export",
            ConsoleWindowKind::Plate => "plate",
            ConsoleWindowKind::Ai => "ai",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ConsoleWindowKind::Export => "Export",
            ConsoleWindowKind::Plate => "Plate Recognition",
            ConsoleWindowKind::Ai => "AI Evidence",
        }
    }

    pub fn url(self) -> &'static str {
        match self {
            ConsoleWindowKind::Export => "index.html?window=export",
            ConsoleWindowKind::Plate => "index.html?window=plate",
            ConsoleWindowKind::Ai => "index.html?window=ai",
        }
    }

    pub fn default_size(self) -> (f64, f64) {
        match self {
            ConsoleWindowKind::Export => (560.0, 620.0),
            ConsoleWindowKind::Plate => (560.0, 560.0),
            ConsoleWindowKind::Ai => (600.0, 660.0),
        }
    }

    pub fn min_size(self) -> (f64, f64) {
        match self {
            ConsoleWindowKind::Export => (500.0, 560.0),
            ConsoleWindowKind::Plate => (520.0, 480.0),
            ConsoleWindowKind::Ai => (520.0, 520.0),
        }
    }
}
