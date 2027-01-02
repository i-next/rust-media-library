use dioxus::prelude::*;

use crate::models::folder::WatchedFolder;
use crate::services::folder_access;
use crate::ui::components::buttons::btn_ai_scan_part::{ButtonAiScanAll, ButtonAiScanPart};
use crate::{app_state::AppState, database::sqlite, watcher::*};

#[component]
pub fn FoldersPanel() -> Element {
    let pool = use_context::<AppState>().pool.clone();
    let pool_for_folders = pool.clone();

    // Liste des dossiers + ceux qui sont accessibles (vérifiés hors du thread de l'interface)
    let folders = use_resource(move || {
        let pool = pool_for_folders.clone();
        FOLDERS();
        AI_ANALYSIS();
        async move {
            let list = sqlite::get_folders(&pool).await.unwrap_or_default();
            let accessibles = folder_access::accessible_among(
                list.iter().map(|f| (f.id, f.path.clone())).collect(),
            )
                .await;
            (list, accessibles)
        }
    });

    let toggle_folder = Callback::new({
        let pool = pool.clone();
        move |(path, checked): (String, bool)| {
            let pool = pool.clone();
            spawn(async move {
                let _ = sqlite::set_folder_enabled(&pool, &path, checked).await;
                *FOLDERS.write() += 1; // recharge la liste des dossiers
                *MEDIA.write() += 1;
            });
        }
    });

    let delete_folder = Callback::new({
        let pool = pool.clone();
        move |path: String| {
            let pool = pool.clone();
            spawn(async move {
                println!("Deleting folder {}", path);
                match sqlite::remove_folder(&pool, &path).await {
                    Ok(_) => {
                        println!("Folder deleted");
                        *FOLDERS.write() += 1;
                        *MEDIA.write() += 1;
                    }
                    Err(e) => eprintln!("Delete error: {}", e),
                }
            });
        }
    });

    let (liste, accessibles) = folders().unwrap_or_default();

    rsx! {
        div { class: "panel-card",
            div { class: "folder-list",
                for folder in liste {
                    {
                        let accessible = accessibles.contains(&folder.id);
                        render_folder(folder, accessible, toggle_folder.clone(), delete_folder.clone())
                    }
                }
            }
        }
    }
}

fn render_folder(
    folder: WatchedFolder,
    accessible: bool,
    toggle_folder: Callback<(String, bool)>,
    delete_folder: Callback<String>,
) -> Element {
    let path_toggle = folder.path.clone();
    let path_delete = folder.path.clone();
    let new_state = !folder.enabled;

    rsx! {
        div {
            key: "{folder.path}",
            class: if folder.enabled && accessible{
                "folder-item folder-enabled"
            } else {
                "folder-item folder-disabled"
            },
            div { class: "folder-header",
                div { class: "folder-path", "{folder.path}" }
            }
            div { class: "folder-count", "{folder.media_count} média(s)" }

            div { class: "folder-actions",
                button {
                    class: "folder-button",
                    title: if !accessible { "Dossier inaccessible (disque débranché ou supprimé ?)" } else { "" },
                    onclick: move |_| toggle_folder.call((path_toggle.clone(), new_state)),
                    if folder.enabled {
                        if accessible { "🟢" } else { "🔴" }
                    } else {
                        "⚪"
                    }
                }

                if accessible {
                    ButtonAiScanAll { folder: folder.clone() }
                }

                // Toujours visible : on doit pouvoir retirer un dossier qui n'existe plus
                button {
                    class: "folder-button",
                    onclick: move |_| delete_folder.call(path_delete.clone()),
                    "🗑"
                }

                if accessible {
                    ButtonAiScanPart { folder: folder.clone() }
                }
            }
        }
    }
}
