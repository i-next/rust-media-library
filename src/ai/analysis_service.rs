use anyhow::Result;

use sqlx::SqlitePool;

use crate::ai::models::VisionAnalysis;
use crate::ai::prompts::IMAGE_ANALYSIS_PROMPT;
use crate::ai::service::LmStudioService;

use crate::database::ai_repository;

pub struct AnalysisService;

impl AnalysisService {

    pub async fn analyze_or_load(
        pool: &SqlitePool,
        media_id: i64,
        image_path: &str,
    ) -> Result<VisionAnalysis> {

        let model_name =
            "qwen2.5-vl-3b-instruct";

        let analysis_type =
            "image_analysis";

        //
        // 1 - Chercher dans le cache SQLite
        //
        if let Some(record) =
            ai_repository::get_latest_analysis(
                pool,
                media_id,
                model_name,
                analysis_type,
            )
            .await?
        {

            if let Some(raw_json) =
                record.raw_json
            {

                if let Ok(analysis) =
                    serde_json::from_str::<VisionAnalysis>(
                        &raw_json,
                    )
                {

                    println!(
                        "✅ Analyse récupérée depuis SQLite"
                    );

                    return Ok(
                        analysis
                    );
                }
            }
        }

        //
        // 2 - Sinon appeler LM Studio
        //
        println!(
            "🤖 Analyse LM Studio..."
        );

        let start =
            std::time::Instant::now();

        let analysis =
            if image_path
                .to_lowercase()
                .ends_with(".mp4")
                ||
            image_path
                .to_lowercase()
                .ends_with(".mkv")
                ||
            image_path
                .to_lowercase()
                .ends_with(".avi")
                ||
            image_path
                .to_lowercase()
                .ends_with(".mov")
            {

                LmStudioService::analyze_video(
                    image_path
                )
                .await?

            } else {

                LmStudioService::analyze_image(
                    image_path
                )
                .await?
            };

        let elapsed_ms =
            start
                .elapsed()
                .as_millis() as i64;

        //
        // 3 - Sauvegarder en base
        //
        ai_repository::save_analysis(
            pool,
            media_id,
            model_name,
            analysis_type,
            IMAGE_ANALYSIS_PROMPT,
            &analysis,
            elapsed_ms,
        )
        .await?;

        println!(
            "✅ Analyse enregistrée"
        );

        //
        // 4 - Retourner le résultat
        //
        Ok(analysis)
    }
}