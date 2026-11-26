//! Explicit editor destinations shared by the browser and native host.
use serde::Deserialize;

/// Captured editor destination. Runtime handles are strings and never persisted in design files.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EditorTarget {
    /// A sheet view within an explicitly identified open project.
    Sheet {
        /// Process-local project handle; copied projects never share it.
        project: String,
        /// Stable sheet identity, independent of its logical document owner.
        sheet: String,
    },
    /// An independent symbol body draft owned by the current project.
    Symbol {
        /// Runtime draft epoch.
        session: String,
    },
    /// The retained independent template draft.
    Template {
        /// Template session epoch, independent of its published revision.
        session: String,
    },
    /// Project workspace with no active sheet tab.
    Empty {
        /// Process-local project handle.
        project: String,
    },
}
