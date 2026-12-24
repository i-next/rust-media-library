use dioxus::prelude::*;

use crate::ui::components::btn_ai_scan_part::ButtonAiScanPart;
use crate::{app_state::AppState, database::sqlite, watcher::*};
use crate::ai::analysis_service::AnalysisService;


#[derive(Clone, PartialEq)]
pub struct FolderViewModel {
    pub path: String,
    pub enabled: bool,
    pub media_count: i64,
    pub unanalyzed_count: i64,
}



#[component]
pub fn FoldersPanel() -> Element {
    
    let state = use_context::<AppState>();
    let pool = state.pool.clone();
    let thumb_size = use_signal(|| 180);
    let refresh_counter = use_signal(|| 0u64);
    let pool_for_thumbnail_settings = pool.clone();
    let pool_for_rescan = pool.clone();
    let pool_for_folders = pool.clone();
    /*let change_thumbnail_size =
        Callback::new({

            let mut thumb_size =
                thumb_size;

            let pool =
                pool_for_thumbnail_settings.clone();

            move |value: i32| {

                thumb_size.set(value);

                let pool =
                    pool.clone();

                spawn(async move {

                    let _ =
                        sqlite::set_setting(
                            &pool,
                            "thumbnail_size",
                            &value.to_string(),
                        )
                        .await;
                });
            }
        });*/
    let folders = use_resource(move || {
        let pool = pool_for_folders.clone();
        FOLDERS();
        AI_ANALYSIS();
        async move { sqlite::get_folders(&pool).await.unwrap_or_default() }
    });


   
    let analyze_folder =
        Callback::new({
            let pool = pool.clone();
            let mut refresh = refresh_counter; // AJOUT

            move |folder_path: String| {
                let pool = pool.clone();

                spawn(async move {
                    println!("Analyse IA dossier : {}", folder_path);

                    let media_list = sqlite::get_visible_media(&pool, &[])
                        .await
                        .unwrap_or_default();

                    for media in media_list {
                        if !media.path.starts_with(&folder_path) || media.has_ai_analysis {
                            continue;
                        }

                        println!("Analyse {}", media.filename);

                        
                        match AnalysisService::reanalyze(&pool, media.id, &media.path, &media.media_type).await {
                            Ok(_) => refresh += 1,
                            Err(e) => eprintln!("Échec sur {} : {e}", media.filename),
                        }
                    }

                    println!("Analyse terminée");
                });
            }
        });
    let toggle_folder = Callback::new({

        let pool =
            pool_for_rescan.clone();

        let mut refresh =
            refresh_counter;

        move |(path, checked): (String, bool)| {

            let pool =
                pool.clone();

            spawn(async move {

                let _ =
                    sqlite::set_folder_enabled(
                        &pool,
                        &path,
                        checked,
                    )
                    .await;

                let current =
                    refresh();

                refresh.set(
                    current + 1
                );
            });
        }
    });



    let delete_folder = Callback::new({

        let pool =
            pool_for_rescan.clone();

        let mut refresh =
            refresh_counter;

        move |path: String| {

            let pool =
                pool.clone();

            spawn(async move {

                println!(
                    "Deleting folder {}",
                    path
                );

                match sqlite::remove_folder(
                    &pool,
                    &path,
                )
                .await {

                    Ok(_) => {

                        println!(
                            "Folder deleted"
                        );

                        let current =
                            refresh();

                        refresh.set(
                            current + 1
                        );
                    }

                    Err(e) => {

                        eprintln!(
                            "Delete error: {}",
                            e
                        );
                    }
                }
            });
        }
    });
    rsx! {

        div {
            
            class: "panel-card",
            div {

                class: "folder-list",

                 for folder in folders().unwrap_or_default() {
                    
                   div {
                        key: "{folder.path}",
                        class: if folder.enabled {
                            "folder-item folder-enabled"
                        } else {
                            "folder-item folder-disabled"
                        },

                        div {

                            class: "folder-header",

                            div {

                                class: "folder-path",

                                "{folder.path}"
                            }
                        }

                        div {

                            class: "folder-count",

                            "{folder.media_count} média(s)"
                        }

                        div {

                            class: "folder-actions",
                            button {

                                class: "folder-button",

                                onclick: {

                                    let callback =
                                        analyze_folder.clone();

                                    let path =
                                        folder.path.clone();

                                    move |_| {

                                        callback.call(
                                            path.clone()
                                        );
                                    }
                                },

                                "🤖"
                            }
                            button {

                                class: "folder-button",

                                onclick: {

                                    let callback =
                                        toggle_folder.clone();

                                    let path =
                                        folder.path.clone();

                                    let new_state =
                                        !folder.enabled;

                                    move |_| {

                                        callback.call((
                                            path.clone(),
                                            new_state,
                                        ));
                                    }
                                },

                                if folder.enabled {
                                    "🟢"
                                } else {
                                    "🔴"
                                }
                            }

                            button {

                                class: "folder-button",

                                onclick: {

                                    let callback =
                                        delete_folder.clone();

                                    let path =
                                        folder.path.clone();

                                    move |_| {

                                        callback.call(
                                            path.clone()
                                        );
                                    }
                                },

                                "🗑"
                            }
                            ButtonAiScanPart {
                                folder: folder.clone(),                                
                            }                            
                        }
                    }
                }
            }
        }
    }
}
