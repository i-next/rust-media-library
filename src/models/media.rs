#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct MediaFile {
    pub id: i64,
    pub path: String,
    pub filename: String,
    pub extension: String,
    pub media_type: String,
    pub folder_id: i64,
    pub thumbnail_path: Option<String>,

    pub file_size: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,

    pub duration: Option<f64>,
    pub favorite: bool,



    pub has_ai_analysis: bool,

    pub category_name: Option<String>,

    pub black_and_white: bool,

    pub has_copy: bool,

}
