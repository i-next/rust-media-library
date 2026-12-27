use anyhow::Result;
use sqlx::SqlitePool;
use std::time::Instant;

use crate::{
    database::sqlite,
    services::{scan_progress::ScanReporter, scanner::scan_folder, thumbnails, video_thumbnails},
    watcher::FOLDERS,
};

pub struct ScanProgress {
    pub current: usize,
    pub total: usize,
}

pub async fn rescan_library(
    pool: &SqlitePool,
    folder: &str,
    folder_id: &i64,
    reporter: ScanReporter,
) -> Result<()> {
    let started = Instant::now();
    reporter.info(format!("🔍 Recherche des fichiers dans {folder}…"));

    // Parcours du disque hors du thread de l'interface
    let medias = {
        let folder = folder.to_string();
        let folder_id = *folder_id;
        tokio::task::spawn_blocking(move || scan_folder(&folder, &folder_id)).await?
    };

    let total = medias.len();
    reporter.total(total);
    reporter.info(format!("📂 {total} fichier(s) trouvé(s)"));

    let (mut ajoutes, mut ignores, mut erreurs) = (0usize, 0usize, 0usize);
    let mut thumbs = 0usize;
    let mut thumbs_ms: u128 = 0;
    let mut cancelled = false;

    for (index, media) in medias.iter().enumerate() {
        if reporter.is_cancelled() {
            cancelled = true;
            reporter.info("⏹ Arrêt demandé par l'utilisateur");
            break;
        }
        if (index + 1) % 50 == 0 {
            *FOLDERS.write() += 1;
        }
        reporter.info(format!("→ {}", media.filename));

        // 1. Insertion en base
        match sqlite::insert_media(pool, media, folder_id).await {
            Ok(true) => ajoutes += 1,
            Ok(false) => {
                ignores += 1;
                reporter.info("   ↷ déjà présent, ignoré");
                reporter.progress(index + 1);
                continue;
            }
            Err(e) => {
                erreurs += 1;
                reporter.error(format!("   ❌ insertion : {e:#}"));
                reporter.progress(index + 1);
                continue;
            }
        }

        // 2. Miniature (dans un thread dédié, avec mesure du temps)
        let start = Instant::now();
        let path = media.path.clone();
        let thumb = match media.media_type.as_str() {
            "image" => Some(
                tokio::task::spawn_blocking(move || {
                    thumbnails::generate_thumbnail(&path).map_err(|e| e.to_string())
                })
                    .await?,
            ),
            "video" => Some(
                tokio::task::spawn_blocking(move || {
                    video_thumbnails::generate_video_thumbnail(&path).map_err(|e| e.to_string())
                })
                    .await?,
            ),
            _ => None,
        };
        let ms = start.elapsed().as_millis();

        match thumb {
            None => reporter.ok("   ✅ ajouté (pas de miniature pour ce type)"),
            Some(Ok(thumbnail_path)) => {
                match sqlite::update_thumbnail(pool, &media.path, &thumbnail_path).await {
                    Ok(_) => {
                        thumbs += 1;
                        thumbs_ms += ms;
                        reporter.ok(format!("   ✅ ajouté — miniature en {ms} ms"));
                    }
                    Err(e) => {
                        erreurs += 1;
                        reporter.error(format!("   ❌ enregistrement de la miniature : {e:#}"));
                    }
                }
            }
            Some(Err(e)) => {
                erreurs += 1;
                reporter.error(format!("   ⚠️ ajouté, mais miniature impossible ({ms} ms) : {e}"));
            }
        }

        reporter.progress(index + 1);
    }

    let moyenne = if thumbs > 0 { thumbs_ms / thumbs as u128 } else { 0 };
    let etat = if cancelled { "Annulé" } else { "Terminé" };
    reporter.summary(format!(
        "{etat} — {ajoutes} ajouté(s), {ignores} ignoré(s), {erreurs} erreur(s) sur {total} fichier(s) en {:.1} s (miniature : {moyenne} ms en moyenne)",
        started.elapsed().as_secs_f32()
    ));

    Ok(())
}

pub async fn rescan_all_folders(pool: &SqlitePool) -> Result<()> {
    let folders = sqlite::get_folders(pool).await?;

    for folder in folders {
        if folder.enabled {
            // Pas de popin ici : les messages vont seulement dans la console
            rescan_library(pool, &folder.path, &folder.id, ScanReporter::silent()).await?;
        }
    }

    Ok(())
}
