use anyhow::{anyhow, Context, Result};

use base64::{engine::general_purpose, Engine as _};

use serde_json::json;
use std::collections::{HashMap, HashSet};
use crate::ai::models::VisionAnalysis;
use crate::ai::prompts::IMAGE_ANALYSIS_PROMPT;
use crate::ai::video_service::VideoService;
use crate::services::{storage_service, ai_service::optimize_descriptions};


pub struct LmStudioService;

fn mime_for(path: &str) -> &'static str {
    match std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        _ => "image/jpeg",
    }
}

impl LmStudioService {
    const API_URL: &'static str = "http://127.0.0.1:1234/v1/chat/completions";

    const MODEL_NAME: &'static str = "qwen3-vl-4b-instruct";

    /// Image du catalogue : on analyse sa miniature (rapide), comme avant.
    pub async fn analyze_image(image_path: &str) -> Result<VisionAnalysis> {
        let thumb_path = storage_service::thumbnail_path(image_path);
        println!("analyse path: {}", thumb_path.display());
        Self::analyze_file(&thumb_path.to_string_lossy()).await
    }

    /// Analyse directement le fichier image indiqué
    /// (frame extraite d'une vidéo, ou toute image qui n'a pas de miniature).
    pub async fn analyze_file(path: &str) -> Result<VisionAnalysis> {
        let image_bytes =
            std::fs::read(path).with_context(|| format!("lecture de l'image {path}"))?;
        let image_base64 = general_purpose::STANDARD.encode(image_bytes);
        let mime = mime_for(path);
        println!("mime type: {mime}");
        let payload = json!({
            "model": Self::MODEL_NAME,
            "temperature": 0.1,
            "messages": [
                {
                    "role": "user",
                    "content": [
                        { "type": "text", "text": IMAGE_ANALYSIS_PROMPT },
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": format!("data:{mime};base64,{image_base64}")
                            }
                        }
                    ]
                }
            ]
        });

        let response = reqwest::Client::new()
            .post(Self::API_URL)
            .json(&payload)
            .send()
            .await
            .context("connexion à LM Studio")?;

        if !response.status().is_success() {
            return Err(anyhow!("LM Studio a répondu {}", response.status()));
        }

        let json_response: serde_json::Value = response.json().await?;

        let content = json_response["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| anyhow!("Réponse LM Studio invalide"))?;

        println!("=================");
        println!("CONTENT BRUT LM STUDIO");
        println!("=================");
        println!("{}", content);
        println!("=================");

        let cleaned_content = content
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        let analysis: VisionAnalysis = serde_json::from_str(cleaned_content)
            .with_context(|| format!("JSON de l'IA illisible : {cleaned_content}"))?;

        Ok(analysis)
    }

    pub async fn analyze_video(video_path: &str) -> Result<VisionAnalysis> {
        let frames = VideoService::extract_keyframes(video_path)?;

        if frames.is_empty() {
            return Err(anyhow!("Aucune frame extraite"));
        }

        let total = frames.len();
        let mut descriptions = Vec::new();
        let mut tags = HashSet::new();
        let mut categories = HashMap::<String, usize>::new();
        let mut noir_et_blanc = 0usize;
        let mut analysees = 0usize;
        let mut derniere_erreur: Option<anyhow::Error> = None;

        for frame in frames {
            println!("frame: {}", frame);

            // Les frames sont lues directement : elles n'ont pas de miniature
            match Self::analyze_file(&frame).await {
                Ok(analysis) => {
                    analysees += 1;
                    if analysis.black_and_white {
                        noir_et_blanc += 1;
                    }
                    descriptions.push(analysis.description);
                    for tag in analysis.tags {
                        tags.insert(tag);
                    }
                    if let Some(category) = analysis.category {
                        *categories.entry(category).or_insert(0) += 1;
                    }
                }
                Err(e) => {
                    eprintln!("frame {frame} : {e:#}");
                    derniere_erreur = Some(e);
                }
            }
        }

        // Une frame qui échoue ne fait plus échouer toute la vidéo
        if analysees == 0 {
            return Err(derniere_erreur.unwrap_or_else(|| anyhow!("Aucune frame analysée")));
        }
        if analysees < total {
            eprintln!("vidéo partiellement analysée : {analysees}/{total} frames");
        }

        let final_category = categories
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(cat, _)| cat);
        let final_description = optimize_descriptions(&descriptions.join(" ")).await;
        Ok(VisionAnalysis {
            description: final_description.unwrap_or_default(),
            tags: tags.into_iter().collect(),
            category: final_category,
            confidence: None,
            // noir et blanc si la majorité des frames analysées le sont
            black_and_white: noir_et_blanc * 2 > analysees,
        })
    }
}
