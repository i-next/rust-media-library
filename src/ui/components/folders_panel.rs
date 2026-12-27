use dioxus::prelude::*;

use crate::ui::components::btn_ai_scan_part::{ButtonAiScanPart, ButtonAiScanAll};
use crate::{app_state::AppState, database::sqlite, watcher::*};


#[component]
pub fn FoldersPanel() -> Element {
    
    let state = use_context::<AppState>();
    let pool = state.pool.clone();
    let pool_for_rescan = pool.clone();
    let pool_for_folders = pool.clone();

    let folders = use_resource(move || {
        let pool = pool_for_folders.clone();
        FOLDERS();
        AI_ANALYSIS();
        async move { sqlite::get_folders(&pool).await.unwrap_or_default() }
    });
    
    let toggle_folder = Callback::new({

        let pool =
            pool_for_rescan.clone();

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

                *FOLDERS.write() += 1; // recharge la liste des dossiers
                *MEDIA.write() += 1;
            });
        }
    });



    let delete_folder = Callback::new({

        let pool =
            pool_for_rescan.clone();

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

                        *FOLDERS.write() += 1; // recharge la liste des dossiers
                        *MEDIA.write() += 1;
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
                            ButtonAiScanAll { folder: folder.clone() }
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
                             ButtonAiScanPart { folder: folder.clone() }
                        }
                    }
                }
            }
        }
    }
}
