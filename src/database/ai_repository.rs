use anyhow::Result;

use sqlx::{
    Row,
    SqlitePool,
};

use crate::ai::models::VisionAnalysis;

#[derive(Debug, Clone)]
pub struct AiAnalysisRecord {

    pub id: i64,

    pub media_id: i64,

    pub model_name: String,

    pub analysis_type: String,

    pub result_text: String,

    pub raw_json: Option<String>,

    pub confidence: Option<f64>,

    pub processing_time_ms: Option<i64>,

    pub created_at: String,
}

pub async fn get_latest_analysis(
    pool: &SqlitePool,
    media_id: i64,
    model_name: &str,
    analysis_type: &str,
) -> Result<Option<AiAnalysisRecord>> {

    let row = sqlx::query(
        r#"
        SELECT
            id,
            media_id,
            model_name,
            analysis_type,
            result_text,
            raw_json,
            confidence,
            processing_time_ms,
            created_at
        FROM ai_analysis
        WHERE media_id = ?
          AND model_name = ?
          AND analysis_type = ?
        ORDER BY created_at DESC
        LIMIT 1
        "#
    )
    .bind(media_id)
    .bind(model_name)
    .bind(analysis_type)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    Ok(Some(AiAnalysisRecord {

        id: row.get("id"),

        media_id: row.get("media_id"),

        model_name: row.get("model_name"),

        analysis_type: row.get("analysis_type"),

        result_text: row.get("result_text"),

        raw_json: row.get("raw_json"),

        confidence: row.get("confidence"),

        processing_time_ms:
            row.get("processing_time_ms"),

        created_at:
            row.get("created_at"),
    }))
}

pub async fn save_analysis(
    pool: &SqlitePool,
    media_id: i64,
    model_name: &str,
    analysis_type: &str,
    prompt: &str,
    analysis: &VisionAnalysis,
    processing_time_ms: i64,
) -> Result<()> {

    let raw_json =
        serde_json::to_string_pretty(
            analysis
        )?;

    sqlx::query(
        r#"
        INSERT INTO ai_analysis (
            media_id,
            model_name,
            analysis_type,
            prompt,
            result_text,
            raw_json,
            confidence,
            processing_time_ms
        )
        VALUES (
            ?, ?, ?, ?, ?, ?, ?, ?
        )
        "#
    )
    .bind(media_id)
    .bind(model_name)
    .bind(analysis_type)
    .bind(prompt)
    .bind(&analysis.description)
    .bind(&raw_json)
    .bind(
        analysis
            .confidence
            .map(|v| v as f64)
    )
    .bind(processing_time_ms)
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE media
             SET black_and_white = CASE WHEN json_valid(?1) THEN json_extract(?1, '$.black_and_white') END
             WHERE id = ?2",
    )
        .bind(&raw_json)
        .bind(media_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn delete_analysis(
    pool: &SqlitePool,
    media_id: i64,
) -> Result<()> {

    sqlx::query(
        r#"
        DELETE FROM ai_analysis
        WHERE media_id = ?
        "#
    )
    .bind(media_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_analysis_json(
    pool: &SqlitePool,
    media_id: i64,
) -> Result<Option<VisionAnalysis>> {
    println!(
        "Recherche analyse pour media_id={}",
        media_id
    );
    let row = sqlx::query(
        r#"
        SELECT raw_json
        FROM ai_analysis
        WHERE media_id = ?
        ORDER BY created_at DESC
        LIMIT 1
        "#
    )
    .bind(media_id)
    .fetch_optional(pool)
    .await?;
    
    let Some(row) = row else {
        return Ok(None);
    };

    let raw_json: String =
        row.get("raw_json");
    println!(
            "Analyse trouvée : {}",
            raw_json
        );
    let analysis =
        serde_json::from_str::<VisionAnalysis>(
            &raw_json
        )?;

    Ok(Some(analysis))
}


