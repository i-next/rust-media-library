use anyhow::Result;

use sqlx::SqlitePool;
use colored::Colorize;

use crate::ai::models::VisionAnalysis;
use crate::ai::service::LmStudioService;
use crate::database::sqlite;

use crate::database::ai_repository;

pub struct AnalysisService;

impl AnalysisService {

    pub async fn reanalyze(
        pool: &SqlitePool,
        media_id: i64,
        media_path: &str,
        media_type: &str,
    ) -> Result<VisionAnalysis> {

        ai_repository::delete_analysis(
            pool,
            media_id,
        )
        .await?;

        let analysis =

            if media_type == "video" {
                println!("analyse fichier vidéo");
                LmStudioService::analyze_video(
                    media_path
                )
                .await?

            } else {

                LmStudioService::analyze_image(
                    media_path
                )
                .await?
            };

        sqlite::clear_ai_tags(
            pool,
            media_id,
        )
        .await?;

        sqlite::apply_ai_tags(
            pool,
            media_path,
            &analysis.tags,
        )
        .await?;

        if let Some(category) =
            &analysis.category
        {
            println!(
                "Catégorie IA = {}",
                category
            );

            sqlite::apply_ai_category(
                pool,
                media_id,
                category,
            )
            .await?;
        }

        ai_repository::save_analysis(
            pool,
            media_id,
            "qwen3-vl-4b-instruct",
            "image_description",
            "",
            &analysis,
            0,
        )
        .await?;
        sqlite::reindex_media(pool, media_id).await?;
        Ok(analysis)
    }
}