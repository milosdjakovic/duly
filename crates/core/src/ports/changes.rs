use std::path::Path;

/// What changed in a vault, as the core hears of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// Files that changed, appeared or went away (vault-relative, `/`), once per burst. `""`
    /// means "the whole vault": reload everything.
    Files(Vec<String>),
    /// The vault can (true) or can't (false) be reached; sent only when it changes.
    Reachable(bool),
}

/// Reporting stops when this is dropped.
pub type Watching = Box<dyn Send + Sync>;

/// Tells the core when a vault changed outside it (decision 0032). Adapters: watching the folder
/// (now); the vault server's events (later).
pub trait Changes: Send + Sync {
    /// Starts reporting changes to the vault at `root`, which may not exist yet. `report` is
    /// called from the adapter's own thread.
    fn watch(&self, root: &Path, report: Box<dyn Fn(Change) + Send + 'static>) -> Watching;
}
