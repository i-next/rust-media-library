use anyhow::Result;
use sqlx::SqlitePool;

use crate::{
    database::sqlite,
    services::{scanner::scan_folder, thumbnails},
};
use std::time::Instant;
use colored::Colorize; 
// #[derive(Clone)]
pub struct ScanProgress {
    pub current: usize,
    pub total: usize,
}

pub async fn rescan_library(
    pool: &SqlitePool,
    folder: &str,
    folder_id: &i64,
) -> Result<()> {
    println!("Début du scan de rescan library: {}", folder);

    let medias = scan_folder(folder, folder_id);



    let total = medias.len();
    println!("{} médias trouvés", total);
    for (index, media) in medias.iter().enumerate() {

        sqlite::insert_media(pool, media, folder_id).await?;
        println!("media index: {}",index);
        println!("media type: {}", media.media_type);
        if media.media_type == "image" {
            let start_thumb = Instant::now();
            match thumbnails::generate_thumbnail(&media.path) {
                Ok(thumbnail_path) => {
                    let duration_thumb = start_thumb.elapsed();
                    println!(
                        "Durée generate thumb: {}",
                        format!("{:?}", duration_thumb).green()
                    );
                    sqlite::update_thumbnail(pool, &media.path, &thumbnail_path).await?;
                }

                Err(e) => {
                    eprintln!("Erreur miniature {} : {}", media.filename, e);
                }
            }
        }
        if media.media_type == "video" {
            println!("AVANT THUMB");

            match crate::services::video_thumbnails::generate_video_thumbnail(&media.path) {
                Ok(thumbnail_path) => {
                    sqlite::update_thumbnail(pool, &media.path, &thumbnail_path).await?;
                }

                Err(e) => {
                    eprintln!("Erreur miniature vidéo {} : {}", media.filename, e);
                }
            }
        }
    }
    /* let deleted = sqlite::delete_missing_media(pool).await?;

    println!("{} fichiers supprimés de l'index", deleted);*/
    println!("Scan terminé");

    Ok(())
}
pub async fn rescan_all_folders(
    pool: &SqlitePool,
) -> Result<()> {
    let folders = sqlite::get_folders(pool).await?;

    for folder in folders {
        if folder.enabled {
            rescan_library(pool, &folder.path, &folder.id).await?;
        }
    }

    Ok(())
}
