use sqlx::SqlitePool;
use std::time::Instant;

use crate::ai::analysis_service::AnalysisService;
use crate::database::sqlite;
use crate::services::scan_progress::ScanReporter;
use crate::watcher::AI_ANALYSIS;

pub async fn analyze_folder_batch(pool: &SqlitePool, folder_id: i64, limit: i64, reporter: ScanReporter) {
    let started = Instant::now();
    reporter.info("🔍 Recherche des médias sans analyse IA…");
    if limit < i64::MAX {
        reporter.info(format!("(lot limité à {limit} médias)"));
    }
    // Tous les médias sans analyse du dossier, en une seule lecture
    let medias = match sqlite::get_unanalyzed_media_in_folder(pool, folder_id, limit).await {
        Ok(m) => m,
        Err(e) => {
            reporter.error(format!("❌ Lecture des médias : {e:#}"));
            return;
        }
    };

    let total = medias.len();
    reporter.total(total);
    reporter.info(format!("🖼 {total} média(s) à analyser"));

    let (mut ok, mut erreurs) = (0usize, 0usize);
    let mut total_ms: u128 = 0;
    let mut cancelled = false;

    for (i, media) in medias.iter().enumerate() {
        if reporter.is_cancelled() {
            cancelled = true;
            reporter.info("⏹ Arrêt demandé par l'utilisateur");
            break;
        }

        reporter.info(format!("→ {}", media.filename));
        let t = Instant::now();

        match AnalysisService::reanalyze(pool, media.id, &media.path, &media.media_type).await {
            Ok(_) => {
                let ms = t.elapsed().as_millis();
                ok += 1;
                total_ms += ms;
                reporter.ok(format!("   ✅ analysé en {:.1} s", ms as f64 / 1000.0));
                *AI_ANALYSIS.write() += 1; // compteurs et panneaux se mettent à jour au fil de l'eau
            }
            Err(e) => {
                erreurs += 1;
                reporter.error(format!("   ❌ {e:#}"));
            }
        }

        reporter.progress(i + 1);
    }

    let moyenne = if ok > 0 { total_ms as f64 / ok as f64 / 1000.0 } else { 0.0 };
    let etat = if cancelled { "Annulé" } else { "Terminé" };
    reporter.summary(format!(
        "{etat} — {ok} analysé(s), {erreurs} erreur(s) sur {total} média(s) en {:.0} s (moyenne : {moyenne:.1} s par média)",
        started.elapsed().as_secs_f32()
    ));
}