use crate::models::folder::WatchedFolder;
use crate::models::media::MediaFile;
/*use crate::models::tag::Tag;*/
use anyhow::Result;
use sqlx::{SqlitePool, migrate::Migrator, sqlite::SqlitePoolOptions};
use std::fs;
/*use crate::models::tag::TagCount;*/
use crate::services::ai_service::normalize_tag;
use std::time::Instant;
use anyhow::Context as _;
use colored::Colorize;
use crate::app_state::{BLACK_AND_WHITE_ONLY, FAVORITE, SEARCH_TEXT, VIDEO_FILTER};
use dioxus::prelude::Readable;
use crate::models::library_stats::LibraryStats;
use crate::services::folder_access;
static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

pub async fn init_database() -> Result<SqlitePool> {
    let current = std::env::current_dir()?;

    fs::create_dir_all("storage")?;

    let db_file = current.join("storage").join("library.db");

    if !db_file.exists() {
        std::fs::File::create(&db_file)?;
    }

    let database_url = format!("sqlite://{}", db_file.to_string_lossy());

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    match MIGRATOR.run(&pool).await {
        Ok(_) => println!("Toutes les migrations appliquées"),
        Err(e) => {
            eprintln!("Erreur migration : {e:?}");
            return Err(e.into());
        }
    }

    println!("Base SQLite initialisée");

    Ok(pool)
}

pub async fn get_visible_media(
    pool: &SqlitePool,
    category_ids: &[i64],
) -> Result<Vec<MediaFile>> {
    let bw_only = *BLACK_AND_WHITE_ONLY.peek();
    let favorite_only = *FAVORITE.peek();
    let video_only = *VIDEO_FILTER.peek();
    let search = fts_query(&SEARCH_TEXT.peek());
    let ids_json = serde_json::to_string(category_ids)?; // ex. "[3,7]"
    let sort_field = get_setting(pool,"sort_mode")
        .await
        .unwrap_or_else(|| "id".to_string());
    let order_by = match sort_field.as_str() {
        "filename" => "m.filename COLLATE NOCASE ASC, m.id ASC",
        "size" => "m.file_size ASC, m.id ASC",
        "extension" => "m.extension COLLATE NOCASE ASC, m.id ASC",
        _ => "m.id ASC",
    };
    let accessible = folder_access::accessible_folder_ids(pool, false).await?;
    let accessible_json = serde_json::to_string(&accessible)?;
    let sql = format!(
        r#"
        SELECT
            m.path,
            m.filename,
            m.extension,
            m.media_type,
            m.thumbnail_path,
            m.file_size,
            m.width,
            m.height,
            m.duration,
            m.favorite,
            m.id,
            m.black_and_white,
            EXISTS (
                SELECT 1 FROM ai_analysis ai WHERE ai.media_id = m.id
            ) AS has_ai_analysis,
            (
                SELECT c.name
                FROM media_categories mc
                JOIN categories c ON c.id = mc.category_id
                WHERE mc.media_id = m.id
                ORDER BY c.name
                LIMIT 1
            ) AS category_name,
            m.folder_id,
            EXISTS (
                SELECT 1 FROM media_copies mcp WHERE mcp.media_id = m.id
            ) AS has_copy
        FROM media m
        JOIN folders f
            ON f.id = m.folder_id
           AND f.enabled = 1
        WHERE (
            json_array_length(?1) = 0
            OR EXISTS (
                SELECT 1
                FROM media_categories mc
                WHERE mc.media_id = m.id
                  AND mc.category_id IN (SELECT value FROM json_each(?1))
            )
        )
        AND (?2 = 0 OR COALESCE(m.black_and_white, 0) = 1)
        AND (?3 = 0 OR m.favorite = 1)
        AND (?4 = '' OR m.id IN (SELECT rowid FROM media_fts WHERE media_fts MATCH ?4))
        AND (?5 = 0 OR m.media_type = 'video')
        AND m.folder_id IN (SELECT value FROM json_each(?6))
        ORDER BY {order_by}
        "#,
    );

    let rows = sqlx::query_as::<_, MediaRow>(&sql)
        .bind(ids_json)
        .bind(bw_only as i64)
        .bind(favorite_only as i64)
        .bind(search)
        .bind(video_only as i64)
        .bind(accessible_json)
        .fetch_all(pool)
        .await
        .context("get_visible_media : échec de la requête SQL")?;

    rows.into_iter()
        .map(|r| {
            let id = r.10;
            Ok(MediaFile {
                path: r.0,
                filename: r.1,
                extension: r.2,
                media_type: r.3,
                thumbnail_path: r.4,
                file_size: r
                    .5
                    .map(u64::try_from)
                    .transpose()
                    .with_context(|| format!("média {id} : file_size invalide"))?,
                width: r
                    .6
                    .map(u32::try_from)
                    .transpose()
                    .with_context(|| format!("média {id} : width invalide"))?,
                height: r
                    .7
                    .map(u32::try_from)
                    .transpose()
                    .with_context(|| format!("média {id} : height invalide"))?,
                duration: r.8,
                favorite: r.9 != 0,
                id: r.10,
                black_and_white: r.11 != 0,
                has_ai_analysis: r.12 != 0,
                category_name: r.13,
                folder_id: r.14,
                has_copy: r.15 != 0,
            })
        })
        .collect::<Result<Vec<_>>>()
        .context("get_visible_media : conversion des lignes en MediaFile")

}

pub async fn insert_media(pool: &SqlitePool, media: &MediaFile, folder_id: &i64) -> Result<bool> {
    let start_insert_bdd = Instant::now();

    let res = sqlx::query(
        r#"
        INSERT OR IGNORE INTO media (
            path,
            filename,
            extension,
            media_type,
            file_size,
            width,
            height,
            duration,
            favorite,
            folder_id
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
        .bind(&media.path)
        .bind(&media.filename)
        .bind(&media.extension)
        .bind(&media.media_type)
        .bind(media.file_size.map(|v| v as i64))
        .bind(media.width.map(|v| v as i64))
        .bind(media.height.map(|v| v as i64))
        .bind(media.duration)
        .bind(media.favorite)
        .bind(folder_id)
        .execute(pool)
        .await
        .with_context(|| format!("insert_media({})", media.path))?;

    let inserted = res.rows_affected() > 0;
    if inserted {
        println!("INSERT media ok (id {})", res.last_insert_rowid());
    } else {
        eprintln!("INSERT ignoré (doublon) : {}", media.path);
    }

    println!(
        "Durée insert bdd: {}",
        format!("{:?}", start_insert_bdd.elapsed()).yellow()
    );
    Ok(inserted)
}

pub async fn update_thumbnail(
    pool: &SqlitePool,
    media_path: &str,
    thumbnail_path: &str,
) -> Result<()> {
    let start_updatebdd = Instant::now();
    sqlx::query(
        r#"
        UPDATE media
        SET thumbnail_path = ?
        WHERE path = ?
        "#,
    )
    .bind(thumbnail_path)
    .bind(media_path)
    .execute(pool)
    .await?;
    let duration_update = start_updatebdd.elapsed();
    println!(
        "Durée update bdd: {}",
        format!("{:?}", duration_update).red()
    );
    Ok(())
}

pub async fn add_folder(
    pool: &SqlitePool,
    path: &str,
) -> Result<i64> {

    // Insérer le dossier et récupérer son ID
    let id: Option<i64> = sqlx::query_scalar(
        r#"
        INSERT OR IGNORE INTO folders(path)
        VALUES(?)
        RETURNING id
        "#,
    )
        .bind(path)
        .fetch_optional(pool)
        .await?;

    // Si le dossier existe déjà, récupérer son ID
    if let Some(id) = id {
        return Ok(id);
    }

    let id: i64 = sqlx::query_scalar(
        r#"
        SELECT id FROM folders
        WHERE path = ?
        "#,
    )
        .bind(path)
        .fetch_one(pool)
        .await?;

    Ok(id)
}
pub async fn get_folders(pool: &SqlitePool) -> Result<Vec<WatchedFolder>> {
    let rows = sqlx::query_as::<_, (i64,String, bool, i64, i64)>(
        r#"
        SELECT
            f.id,
            f.path,
            f.enabled,

            (
                SELECT COUNT(*)
                FROM media m
                WHERE m.path LIKE f.path || '%'
            ) AS media_count,

            (
                SELECT COUNT(*)
                FROM media m
                WHERE
                    m.path LIKE f.path || '%'

                    AND NOT EXISTS (
                        SELECT 1
                        FROM ai_analysis ai
                        WHERE ai.media_id = m.id
                    )
            ) AS unanalyzed_count

        FROM folders f
        ORDER BY f.path
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| WatchedFolder {
            id: r.0,
            path: r.1,
            enabled: r.2,
            media_count: r.3,
            unanalyzed_count: r.4,

        })
        .collect())
}
pub async fn remove_folder(
    pool: &SqlitePool,
    path: &str,
) -> Result<()> {

    let mut tx =
        pool.begin().await?;

    sqlx::query(
        r#"
        DELETE FROM folders
        WHERE path = ?
        "#
    )
    .bind(path)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        DELETE FROM media
        WHERE path LIKE ?
        "#
    )
    .bind(format!("{path}%"))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    rebuild_filename_search(pool)
        .await?;

    Ok(())
}

pub async fn rebuild_filename_search(
    pool: &SqlitePool,
) -> Result<()> {

    sqlx::query(
        "DELETE FROM media_filename_search"
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO media_filename_search (
            path,
            filename,
            extension,
            media_type
        )
        SELECT
            path,
            filename,
            extension,
            media_type
        FROM media
        "#
    )
    .execute(pool)
    .await?;

    Ok(())
}
type MediaRow = (
    String,         // path
    String,         // filename
    String,         // extension
    String,         // media_type
    Option<String>, // thumbnail_path
    Option<i64>,    // file_size
    Option<i64>,    // width
    Option<i64>,    // height
    Option<f64>,    // duration
    i64,            // favorite
    i64,            // id
    i64,            // black_and_white
    i64,            // has_ai_analysis
    Option<String>, // category_name
    i64,            // folder_id
    i64,            // has_copy
);

fn fts_query(saisie: &str) -> String {
    saisie
        .split_whitespace()
        .map(|t| t.replace('"', ""))
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{t}\"*"))
        .collect::<Vec<_>>()
        .join(" ")
}



pub async fn get_media_by_id(
    pool: &SqlitePool,
    id: i64,
) -> Result<Option<MediaFile>> {
    let row = sqlx::query_as::<
        _,
        (
            String,          // path
            String,          // filename
            String,          // extension
            String,          // media_type
            Option<String>,  // thumbnail_path
            Option<i64>,     // file_size
            Option<i64>,     // width
            Option<i64>,     // height
            Option<f64>,     // duration
            i64,             // favorite
            i64,             // id
            i64,             // black_and_white
            i64,             // has_ai_analysis
            Option<String>,  // category_name
            i64,             // folder_id
            i64,             // has_copy
        ),
    >(
        r#"
        SELECT
            m.path,
            m.filename,
            m.extension,
            m.media_type,
            m.thumbnail_path,
            m.file_size,
            m.width,
            m.height,
            m.duration,
            m.favorite,
            m.id,
            m.black_and_white,
            EXISTS (
                SELECT 1
                FROM ai_analysis ai
                WHERE ai.media_id = m.id
            ) AS has_ai_analysis,

            (
                SELECT GROUP_CONCAT(c.name, ', ')
                FROM media_categories mc
                JOIN categories c ON c.id = mc.category_id
                WHERE mc.media_id = m.id
            ) AS category_name,
            m.folder_id,
            EXISTS (
                SELECT 1 FROM media_copies mcp WHERE mcp.media_id = m.id
            ) AS has_copy
        FROM media m
        WHERE m.id = ?
        "#,
    )
        .bind(id)
        .fetch_optional(pool)
        .await?;

    let current_dir = std::env::current_dir()?;

    Ok(row.map(|r| {
        let thumbnail_path = r.4.map(|thumb| {
            current_dir.join(thumb).to_string_lossy().to_string()
        });

        MediaFile {
            path: r.0,
            filename: r.1,
            extension: r.2,
            media_type: r.3,
            thumbnail_path,
            file_size: r.5.map(|v| v as u64),
            width: r.6.map(|v| v as u32),
            height: r.7.map(|v| v as u32),
            duration: r.8,
            favorite: r.9 != 0,
            id: r.10,
            black_and_white: r.11 != 0,
            has_ai_analysis: r.12 != 0,
            category_name: r.13,
            folder_id: r.14,
            has_copy: r.15 != 0,
        }
    }))
}

pub async fn set_folder_enabled(pool: &SqlitePool, path: &str, enabled: bool) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE folders
        SET enabled = ?
        WHERE path = ?
        "#,
    )
    .bind(enabled)
    .bind(path)
    .execute(pool)
    .await?;

    Ok(())
}


pub async fn apply_ai_tags(
    pool: &SqlitePool,
    media_path: &str,
    tags: &[String],
) -> Result<()> {

    let media_id =
        get_media_id(
            pool,
            media_path,
        )
        .await?
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Media introuvable"
            )
        })?;

    for tag_name in tags {

        let tag =
            normalize_tag(
                tag_name
            );

        //
        // Création du tag si absent
        //
        sqlx::query(
            r#"
            INSERT OR IGNORE
            INTO tags(name)
            VALUES(?)
            "#
        )
        .bind(&tag)
        .execute(pool)
        .await?;

        //
        // Récupération de son id
        //
        let tag_id: i64 =
            sqlx::query_scalar(
                r#"
                SELECT id
                FROM tags
                WHERE name = ?
                "#
            )
            .bind(&tag)
            .fetch_one(pool)
            .await?;

        //
        // Association media/tag
        //
        sqlx::query(
            r#"
            INSERT OR IGNORE
            INTO media_tags(
                media_id,
                tag_id
            )
            VALUES (?, ?)
            "#
        )
        .bind(media_id)
        .bind(tag_id)
        .execute(pool)
        .await?;
    }

    Ok(())
}

pub async fn clear_ai_tags(
    pool: &SqlitePool,
    media_id: i64,
) -> Result<()> {

    sqlx::query(
        r#"
        DELETE
        FROM media_tags
        WHERE media_id = ?
        "#
    )
    .bind(media_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn set_favorite(pool: &SqlitePool, media_id: i64, favorite: bool) -> Result<()> {
    sqlx::query("UPDATE media SET favorite = ?1 WHERE id = ?2")
        .bind(favorite as i64)
        .bind(media_id)
        .execute(pool)
        .await
        .context("set_favorite : échec de la mise à jour")?;
    Ok(())
}
/*pub async fn add_tag(
    pool: &SqlitePool,
    name: &str,
) -> Result<()> {

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO tags(name)
        VALUES(?)
        "#
    )
    .bind(name.trim())
    .execute(pool)
    .await?;

    Ok(())
}
pub async fn get_tags(
    pool: &SqlitePool,
) -> Result<Vec<Tag>> {

    let rows = sqlx::query_as::<_, (i64, String)>(
        r#"
        SELECT id, name
        FROM tags
        ORDER BY name
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(
        rows.into_iter()
            .map(|r| Tag {
                id: r.0,
                name: r.1,
            })
            .collect()
    )
}
pub async fn assign_tag(
    pool: &SqlitePool,
    media_path: &str,
    tag_name: &str,
) -> Result<()> {

    add_tag(pool, tag_name).await?;

    let media_id: i64 =
        sqlx::query_scalar(
            "SELECT id FROM media WHERE path = ?"
        )
        .bind(media_path)
        .fetch_one(pool)
        .await?;

    let tag_id: i64 =
        sqlx::query_scalar(
            "SELECT id FROM tags WHERE name = ?"
        )
        .bind(tag_name)
        .fetch_one(pool)
        .await?;

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO media_tags(
            media_id,
            tag_id
        )
        VALUES(?, ?)
        "#
    )
    .bind(media_id)
    .bind(tag_id)
    .execute(pool)
    .await?;

    Ok(())
}
pub async fn unassign_tag(
    pool: &SqlitePool,
    media_path: &str,
    tag_name: &str,
) -> Result<()> {

    let media_id: i64 =
        sqlx::query_scalar(
            "SELECT id FROM media WHERE path = ?"
        )
        .bind(media_path)
        .fetch_one(pool)
        .await?;

    let tag_id: i64 =
        sqlx::query_scalar(
            "SELECT id FROM tags WHERE name = ?"
        )
        .bind(tag_name)
        .fetch_one(pool)
        .await?;

    sqlx::query(
        r#"
        DELETE FROM media_tags
        WHERE media_id = ?
          AND tag_id = ?
        "#
    )
    .bind(media_id)
    .bind(tag_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_media_tags(
    pool: &SqlitePool,
    media_path: &str,
) -> Result<Vec<Tag>> {

    let rows =
        sqlx::query_as::<_, (i64, String)>(
            r#"
            SELECT
                t.id,
                t.name
            FROM tags t
            JOIN media_tags mt
                ON mt.tag_id = t.id
            JOIN media m
                ON m.id = mt.media_id
            WHERE m.path = ?
            ORDER BY t.name
            "#
        )
        .bind(media_path)
        .fetch_all(pool)
        .await?;

    Ok(
        rows.into_iter()
            .map(|r| Tag {
                id: r.0,
                name: r.1,
            })
            .collect()
    )
}

pub async fn search_media_paths_by_tag(
    pool: &SqlitePool,
    search: &str,
) -> Result<Vec<String>> {

    let rows =
        sqlx::query_scalar::<_, String>(
            r#"
            SELECT DISTINCT m.path
            FROM media m
            JOIN media_tags mt
                ON mt.media_id = m.id
            JOIN tags t
                ON t.id = mt.tag_id
            WHERE LOWER(t.name)
                LIKE LOWER(?)
            "#
        )
        .bind(format!("%{}%", search))
        .fetch_all(pool)
        .await?;

    Ok(rows)
}
pub async fn get_tag_counts(
    pool: &SqlitePool,
) -> Result<Vec<TagCount>> {

    let rows = sqlx::query_as::<_, (String, i64)>(
        r#"
        SELECT
            t.name,
            COUNT(mt.media_id)
        FROM tags t
        LEFT JOIN media_tags mt
            ON mt.tag_id = t.id
        GROUP BY t.id, t.name
        ORDER BY COUNT(mt.media_id) DESC,
                 t.name
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(
        rows.into_iter()
            .map(|r| TagCount {
                name: r.0,
                count: r.1,
            })
            .collect()
    )
}

 */
pub async fn save_ai_analysis(
    pool: &SqlitePool,

    media_id: i64,

    model_name: &str,

    analysis_type: &str,

    result_text: &str,

    raw_json: Option<&str>,
) -> Result<()> {

    sqlx::query(
        r#"
        INSERT INTO ai_analysis (
            media_id,
            model_name,
            analysis_type,
            result_text,
            raw_json
        )
        VALUES (?, ?, ?, ?, ?)
        "#
    )
    .bind(media_id)
    .bind(model_name)
    .bind(analysis_type)
    .bind(result_text)
    .bind(raw_json)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_media_id(
    pool: &SqlitePool,
    path: &str,
) -> Result<Option<i64>> {

    let id =
        sqlx::query_scalar::<_, i64>(
            r#"
            SELECT id
            FROM media
            WHERE path = ?
            "#
        )
        .bind(path)
        .fetch_optional(pool)
        .await?;

    Ok(id)
}

pub async fn get_setting(
    pool: &SqlitePool,
    key: &str,
) -> Option<String> {

    sqlx::query_scalar::<_, String>(
        "SELECT value FROM settings WHERE key = ?"
    )
    .bind(key)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// Écrit un réglage (le crée s'il n'existe pas encore). Inutile si tu l'as déjà.
pub async fn set_setting(pool: &SqlitePool, key: &str, value: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
        .bind(key)
        .bind(value)
        .execute(pool)
        .await
        .with_context(|| format!("set_setting({key})"))?;
    Ok(())
}

/// Enregistre qu'un média a été copié dans un dossier (idempotent).
pub async fn record_media_copy(pool: &SqlitePool, media_id: i64, dest_path: &str) -> Result<()> {
    let mut tx = pool.begin().await?;

    sqlx::query("INSERT OR IGNORE INTO copy_destinations (path) VALUES (?1)")
        .bind(dest_path)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        r#"
        INSERT INTO media_copies (media_id, destination_id)
        SELECT ?1, id FROM copy_destinations WHERE path = ?2
        ON CONFLICT(media_id, destination_id)
        DO UPDATE SET copied_at = CURRENT_TIMESTAMP
        "#,
    )
        .bind(media_id)
        .bind(dest_path)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("record_media_copy({media_id}, {dest_path})"))?;

    tx.commit().await?;
    Ok(())
}

/// Dossiers dans lesquels ce média a déjà été copié, du plus récent au plus ancien.
pub async fn get_media_copy_destinations(pool: &SqlitePool, media_id: i64) -> Result<Vec<String>> {
    let rows = sqlx::query_as::<_, (String,)>(
        r#"
        SELECT d.path
        FROM media_copies mc
        JOIN copy_destinations d ON d.id = mc.destination_id
        WHERE mc.media_id = ?1
        ORDER BY mc.copied_at DESC, d.path
        "#,
    )
        .bind(media_id)
        .fetch_all(pool)
        .await
        .with_context(|| format!("get_media_copy_destinations({media_id})"))?;

    Ok(rows.into_iter().map(|r| r.0).collect())
}

pub async fn apply_ai_category(
    pool: &SqlitePool,
    media_id: i64,
    category: &str,
) -> Result<()> {
    println!(
        "apply_ai_category({}, {})",
        media_id,
        category
    );
    sqlx::query(
        r#"
        INSERT OR IGNORE
        INTO categories(name)
        VALUES(?)
        "#
    )
    .bind(category)
    .execute(pool)
    .await?;

    println!(
        "Category inserted"
    );

    let category_id: i64 =
        sqlx::query_scalar(
            r#"
            SELECT id
            FROM categories
            WHERE name = ?
            "#
        )
        .bind(category)
        .fetch_one(pool)
        .await?;

    sqlx::query(
        r#"
        INSERT OR REPLACE
        INTO media_categories(
            media_id,
            category_id
        )
        VALUES(?, ?)
        "#
    )
    .bind(media_id)
    .bind(category_id)
    .execute(pool)
    .await?;

    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct CategoryCount {

    pub id: i64,

    pub name: String,

    pub count: i64,
}

pub async fn get_category_counts(pool: &SqlitePool) -> Result<Vec<CategoryCount>> {
    let accessible = folder_access::accessible_folder_ids(pool, false).await?;
    let accessible_json = serde_json::to_string(&accessible)?;

    let rows = sqlx::query_as::<_, (i64, String, i64)>(
        r#"
        SELECT
            c.id,
            c.name,
            COUNT(f.id) AS nb
        FROM categories c
        LEFT JOIN media_categories mc ON mc.category_id = c.id
        LEFT JOIN media m ON m.id = mc.media_id
        LEFT JOIN folders f
            ON f.id = m.folder_id
           AND f.enabled = 1
           AND f.id IN (SELECT value FROM json_each(?1))
        GROUP BY c.id, c.name
        HAVING COUNT(f.id) > 0
        ORDER BY c.name COLLATE NOCASE
        "#,
    )
        .bind(accessible_json)
        .fetch_all(pool)
        .await
        .context("get_category_counts : échec de la requête SQL")?;

    Ok(rows
        .into_iter()
        .map(|r| CategoryCount { id: r.0, name: r.1, count: r.2 })
        .collect())
}
pub async fn get_unanalyzed_media_in_folder(
    pool: &SqlitePool,
    folder_id: i64,
    limit: i64,
) -> Result<Vec<MediaFile>> {

    let rows = sqlx::query_as::<
        _,
        (
            i64,
            String,
            String,
            String,
            String,
            i64,
            i64,
        )
    >(
        r#"
        SELECT
            m.id,
            m.path,
            m.filename,
            m.extension,
            m.media_type,
            m.folder_id,
            m.black_and_white
        FROM media m

        WHERE m.folder_id = ?1

            AND NOT EXISTS (
                SELECT 1
                FROM ai_analysis ai
                WHERE ai.media_id = m.id
            )

        ORDER BY m.id

        LIMIT ?2
        "#
    )
    .bind(folder_id)
    .bind(limit)
    .fetch_all(pool)
    .await
        .with_context(|| format!("folder scan({folder_id})"))?;

    Ok(
        rows.into_iter()
            .map(|r| MediaFile {
                id: r.0,
                path: r.1,
                filename: r.2,
                extension: r.3,
                media_type: r.4,
                folder_id: r.5,
                thumbnail_path: None,
                category_name: None,

                width: None,
                height: None,
                duration: None,
                file_size: None,

                favorite: false,
                black_and_white: false,
                has_ai_analysis: false,
                has_copy: false,
            })
            .collect()
    )
}
pub async fn reindex_media(pool: &SqlitePool, media_id: i64) -> Result<()> {
    sqlx::query("DELETE FROM media_fts WHERE rowid = ?1")
        .bind(media_id)
        .execute(pool)
        .await
        .with_context(|| format!("reindex_media({media_id}) : suppression dans media_fts"))?;

    sqlx::query(
        r#"
        INSERT INTO media_fts(rowid, filename, description, tags)
        SELECT m.id, m.filename,
            COALESCE((SELECT CASE WHEN json_valid(ai.raw_json)
                                  THEN json_extract(ai.raw_json, '$.description') END
                      FROM ai_analysis ai WHERE ai.media_id = m.id
                      ORDER BY ai.rowid DESC LIMIT 1), ''),
            COALESCE((SELECT group_concat(je.value, ' ')
                      FROM json_each((SELECT ai.raw_json FROM ai_analysis ai
                                      WHERE ai.media_id = m.id AND json_valid(ai.raw_json)
                                      ORDER BY ai.rowid DESC LIMIT 1), '$.tags') je), '')
        FROM media m WHERE m.id = ?1
        "#,
    )
        .bind(media_id)
        .execute(pool)
        .await
        .with_context(|| format!("reindex_media({media_id}) : insertion dans media_fts"))?;
    Ok(())
}

pub async fn get_fully_copied_destinations(pool: &SqlitePool, media_ids: &[i64]) -> Result<Vec<String>> {
    if media_ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids_json = serde_json::to_string(media_ids)?;

    let rows = sqlx::query_as::<_, (String,)>(
        r#"
        SELECT d.path
        FROM media_copies mc
        JOIN copy_destinations d ON d.id = mc.destination_id
        WHERE mc.media_id IN (SELECT value FROM json_each(?1))
        GROUP BY d.id, d.path
        HAVING COUNT(DISTINCT mc.media_id) = ?2
        ORDER BY MAX(mc.copied_at) DESC, d.path
        "#,
    )
        .bind(ids_json)
        .bind(media_ids.len() as i64)
        .fetch_all(pool)
        .await
        .context("get_fully_copied_destinations")?;

    Ok(rows.into_iter().map(|r| r.0).collect())
}
pub async fn get_library_stats(pool: &SqlitePool) -> Result<LibraryStats> {
    // Médias des dossiers affichés (enabled = 1), en un seul passage
    let (total_media, total_images, total_videos, total_favorites, total_size): (
        i64,
        i64,
        i64,
        i64,
        i64,
    ) = sqlx::query_as(
        r#"
        SELECT
            COUNT(*),
            COALESCE(SUM(m.media_type = 'image'), 0),
            COALESCE(SUM(m.media_type = 'video'), 0),
            COALESCE(SUM(m.favorite = 1), 0),
            COALESCE(SUM(m.file_size), 0)
        FROM media m
        JOIN folders f
            ON f.id = m.folder_id
           AND f.enabled = 1
        "#,
    )
        .fetch_one(pool)
        .await
        .context("get_library_stats : médias")?;

    // Tags utilisés par ces médias uniquement
    let total_tags: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(DISTINCT mt.tag_id)
        FROM media_tags mt
        JOIN media m ON m.id = mt.media_id
        JOIN folders f
            ON f.id = m.folder_id
           AND f.enabled = 1
        "#,
    )
        .fetch_one(pool)
        .await
        .context("get_library_stats : tags")?;

    Ok(LibraryStats {
        total_media,
        total_images,
        total_videos,
        total_favorites,
        total_tags,
        total_size,
    })
}
pub async fn merge_category(
    pool: &sqlx::SqlitePool,
    old_id: i64,
    target_id: i64,
) -> Result<(), sqlx::Error> {
    if old_id == target_id {
        return Err(sqlx::Error::Protocol(
            "Impossible de fusionner une catégorie avec elle-même".into()
        ));
    }

    let mut tx = pool.begin().await?;

    // Vérifier que la catégorie cible existe
    let target_exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM categories WHERE id = ?"
    )
        .bind(target_id)
        .fetch_one(&mut *tx)
        .await?;

    if target_exists == 0 {
        return Err(sqlx::Error::RowNotFound);
    }

    // Transférer les médias vers la catégorie cible
    sqlx::query(
        "UPDATE media_categories SET category_id = ? WHERE category_id = ?"
    )
        .bind(target_id)
        .bind(old_id)
        .execute(&mut *tx)
        .await?;

    // Supprimer l'ancienne catégorie
    sqlx::query(
        "DELETE FROM categories WHERE id = ?"
    )
        .bind(old_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(())
}
pub async fn merge_all_categories(
    pool: &sqlx::SqlitePool,
    proposals: &[(i64, i64)],
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    for &(old_id, target_id) in proposals {
        if old_id == target_id {
            return Err(sqlx::Error::Protocol(
                "Une catégorie ne peut pas être fusionnée avec elle-même".into()
            ));
        }

        // Vérifier que la catégorie cible existe
        let target_exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM categories WHERE id = ?"
        )
            .bind(target_id)
            .fetch_one(&mut *tx)
            .await?;

        if target_exists == 0 {
            return Err(sqlx::Error::RowNotFound);
        }

        // Transférer les médias
        sqlx::query(
            "UPDATE media_categories SET category_id = ? WHERE category_id = ?"
        )
            .bind(target_id)
            .bind(old_id)
            .execute(&mut *tx)
            .await?;

        // Supprimer l'ancienne catégorie
        sqlx::query(
            "DELETE FROM categories WHERE id = ?"
        )
            .bind(old_id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    Ok(())
}