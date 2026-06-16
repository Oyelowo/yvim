/// A configured git remote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remote {
    /// Remote name, e.g. `origin`.
    pub name: String,
    /// Fetch URL.
    pub fetch_url: Option<String>,
    /// Push URL.
    pub push_url: Option<String>,
}
