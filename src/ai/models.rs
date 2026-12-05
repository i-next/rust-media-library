// src/ai/models.rs

use serde::{Deserialize, Serialize};

#[derive(
    Debug,
    Clone,
    PartialEq,
    Serialize,
    Deserialize
)]
pub struct VisionAnalysis {

    pub description: String,

    pub tags: Vec<String>,

    #[serde(default)]
    pub category: Option<String>,

    #[serde(default)]
    pub confidence: Option<f32>,

    #[serde(default)]
    pub black_and_white: bool,
}