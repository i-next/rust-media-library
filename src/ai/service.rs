use anyhow::{anyhow, Result};

use base64::{
    engine::general_purpose,
    Engine as _,
};

use serde_json::json;

use crate::ai::models::VisionAnalysis;
use crate::ai::prompts::IMAGE_ANALYSIS_PROMPT;
use std::collections::HashMap;
use std::collections::HashSet;

use crate::ai::video_service::VideoService;
use crate::services::storage_service;
pub struct LmStudioService;

impl LmStudioService {

    const API_URL: &'static str =
        "http://127.0.0.1:1234/v1/chat/completions";

    const MODEL_NAME: &'static str =
        "qwen3-vl-4b-instruct";

    pub async fn analyze_image(
        image_path: &str,
    ) -> Result<VisionAnalysis> {

        let thumb_path =
            storage_service::thumbnail_path(
                image_path
            );
        /* let image_bytes =
            std::fs::read(image_path)?; */
        let image_bytes =
            std::fs::read(thumb_path)?;

        let image_base64 =
            general_purpose::STANDARD
                .encode(image_bytes);

        let payload = json!({

            "model": Self::MODEL_NAME,

            "temperature": 0.1,

            "messages": [

                {
                    "role": "user",

                    "content": [

                        {
                            "type": "text",

                            "text":
                                IMAGE_ANALYSIS_PROMPT
                        },

                        {
                            "type": "image_url",

                            "image_url": {
                                "url": format!(
                                    "data:image/jpeg;base64,{}",
                                    image_base64
                                )
                            }
                        }
                    ]
                }
            ]
        });

        let client =
            reqwest::Client::new();

        let response =
            client
                .post(Self::API_URL)
                .json(&payload)
                .send()
                .await?;

        if !response.status().is_success() {

            return Err(anyhow!(
                "LM Studio a répondu {}",
                response.status()
            ));
        }

        let json_response:
            serde_json::Value =
            response.json().await?;
        
        let content =
            json_response
                ["choices"][0]
                ["message"]
                ["content"]
                .as_str()
                .ok_or_else(|| {
                    anyhow!(
                        "Réponse LM Studio invalide"
                    )
                })?;
        println!("=================");
        println!("CONTENT BRUT LM STUDIO");
        println!("=================");
        println!("{}", content);
        println!("=================");
        let cleaned_content =
        content
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        println!("=================");
        println!("JSON nettoyé");
        println!("=================");
        println!("{}", cleaned_content);
        println!("=================");

        let analysis: VisionAnalysis =
            serde_json::from_str(
                cleaned_content
            )?;

        Ok(analysis)
    }
    pub async fn analyze_video(
        video_path: &str,
    ) -> Result<VisionAnalysis> {

        let frames =
            VideoService::extract_keyframes(
                video_path
            )?;

        if frames.is_empty() {

            return Err(anyhow!(
                "Aucune frame extraite"
            ));
        }

        let mut descriptions =
            Vec::new();

        let mut tags =
            HashSet::new();

        let mut categories =
            HashMap::<String, usize>::new();

        for frame in frames {

            let analysis =
                Self::analyze_image(
                    &frame
                )
                .await?;

            descriptions.push(
                analysis.description
            );

            for tag in analysis.tags {

                tags.insert(tag);
            }

            if let Some(category) =
                analysis.category
            {

                *categories
                    .entry(category)
                    .or_insert(0) += 1;
            }
        }

        let final_category =
            categories
                .into_iter()
                .max_by_key(|(_, count)| *count)
                .map(|(cat, _)| cat);

        Ok(
            VisionAnalysis {

                description:
                    descriptions.join(" "),

                tags:
                    tags.into_iter()
                        .collect(),

                category:
                    final_category,

                confidence:
                    None,
                
                black_and_white:
                    false,
            }
        )
    }
}