use dioxus::prelude::*;

use crate::ai::analysis_service::AnalysisService;
use crate::models::folder::WatchedFolder;
use crate::watcher::AI_ANALYSIS;
use crate::{app_state::AppState, database::sqlite};

#[component]
pub fn ButtonAiScanPart(folder: WatchedFolder) -> Element {
    let pool = use_context::<AppState>().pool.clone();
    let mut running = use_signal(|| false);
    let folder_id = folder.id;

    rsx! {
        button {
            class: if folder.unanalyzed_count > 0 {
                "folder-button folder-button-warning"
            } else {
                "folder-button folder-button-disabled"
            },
            title: format!("{} média(s) sans analyse IA", folder.unanalyzed_count),
            disabled: folder.unanalyzed_count == 0 || running(),
            onclick: move |_| {
                if running() {
                    return;
                }
                running.set(true);
                let pool = pool.clone();

                spawn(async move {
                    println!("Analyse du dossier {folder_id}");

                    match sqlite::get_unanalyzed_media_in_folder(&pool, folder_id, 100).await {
                        Err(e) => eprintln!("get_unanalyzed_media_in_folder : {e:#}"),
                        Ok(medias) => {
                            println!("{} médias à analyser", medias.len());

                            for media in medias {
                                println!("Analyse {}", media.filename);

                                match AnalysisService::reanalyze(
                                    &pool,
                                    media.id,
                                    &media.path,
                                    &media.media_type,
                                )
                                .await
                                {
                                    Ok(_) => {
                                        // recharge compteurs, listes et panneaux
                                        *AI_ANALYSIS.write() += 1;
                                    }
                                    Err(e) => eprintln!("Échec sur {} : {e:#}", media.filename),
                                }
                            }
                            println!("Batch terminé");
                        }
                    }

                    running.set(false);
                });
            },
            if running() {
                "⏳"
            } else {
                "🚀 {folder.unanalyzed_count}"
            }
        }
    }
}