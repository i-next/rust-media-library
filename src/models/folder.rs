#[derive(Debug, Clone, PartialEq)]
pub struct WatchedFolder {
    pub id: i64,
    pub path: String,
    pub enabled: bool,
    pub media_count: i64,
    pub unanalyzed_count: i64,
}
