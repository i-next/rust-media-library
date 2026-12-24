use dioxus::prelude::*;
use crate::{app_state::AppState, database::sqlite, watcher::SETTINGS, app_state::{BLACK_AND_WHITE_ONLY, SEARCH_TEXT}};
use crate::app_state::FAVORITE;
use crate::database::sqlite::get_setting;
use crate::services::library_service;

#[component]
pub fn HeaderPanel() -> Element {
    let pool = use_context::<AppState>().pool;
    let pool_lecture = pool.clone();
    let pool_for_rescan = pool.clone();
    let pool_sort = pool.clone();
    let pool_for_sort = pool.clone();
    let taille = use_resource(move || {
        let pool = pool_lecture.clone();
        async move {
            SETTINGS(); // relit quand settings change
            sqlite::get_setting(&pool, "thumbnail_size")
                .await
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(256)
        }
    });
    let taille_actuelle = taille().unwrap_or(256);
    let sort_medias = use_resource(move || {
        let pool = pool_sort.clone();
        async move {
            SETTINGS();
            get_setting(&pool, "sort_mode")
                .await
                .unwrap_or_else(|| "id".to_string())
        }
    });
    let mut saisie = use_signal(String::new);

    use_effect(move || {
        let s = saisie();
        spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            if *saisie.peek() == s {
                *SEARCH_TEXT.write() = s;
            }
        });
    });

    rsx! {
    div { class: "toolbar",

        // --- Groupe : bibliothèque ---
        div { class: "toolbar-group",
            button {
                class: "toolbar-button",
                title: "Ajouter un dossier à la bibliothèque",
                onclick: {
                    let pool = pool_for_rescan.clone();
                    move |_| {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            let folder = folder.to_string_lossy().to_string();
                            let pool = pool.clone();
                            spawn(async move {
                                match sqlite::add_folder(&pool, &folder).await {
                                    Ok(folder_id) => {
                                        println!("Dossier ajouté : {} (ID : {})", folder, folder_id);
                                        let _ = library_service::rescan_library(
                                            &pool, &folder, &folder_id,
                                        )
                                        .await;
                                    }
                                    Err(e) => eprintln!("Erreur ajout dossier : {}", e),
                                }
                            });
                        }
                    }
                },
                span { class: "toolbar-icon", "➕" }
                span { "Ajouter un dossier" }
            }
        }

        div { class: "toolbar-separator" }

        // --- Groupe : affichage ---
        div { class: "toolbar-group",
            span { class: "toolbar-label", "Taille :" }
            select {
                class: "toolbar-select",
                onchange: move |e| {
                    let pool = pool.clone();
                    spawn(async move {
                        if let Err(err) = sqlx::query(
                            "UPDATE settings SET value = ? WHERE key = 'thumbnail_size'",
                        )
                        .bind(e.value())
                        .execute(&pool)
                        .await
                        {
                            eprintln!("settings : {err}");
                        }
                    });
                },
                for (valeur, libelle) in [(100, "Petite"), (150, "Moyenne"), (200, "Grande"), (320, "Très grande")] {
                    option {
                        value: "{valeur}",
                        selected: valeur == taille_actuelle,
                        "{libelle}"
                    }
                }
            }

            span { class: "toolbar-label", "Trier par :" }
            select {
                class: "toolbar-select",
                onchange: move |evt| {
                    let pool = pool_for_sort.clone();
                    spawn(async move {
                        if let Err(err) = sqlx::query(
                            "UPDATE settings SET value = ? WHERE key = 'sort_mode'",
                        )
                        .bind(evt.value())
                        .execute(&pool)
                        .await
                        {
                            eprintln!("settings : {err}");
                        }
                    });
                },
                for (valeur, libelle) in [("default", "Défaut"), ("filename", "Nom"), ("size", "Taille"), ("extension", "Extension")] {
                    option {
                        value: "{valeur}",
                        selected: valeur == sort_medias().as_deref().unwrap_or("default"),
                        "{libelle}"
                    }
                }
            }
        }

        div { class: "toolbar-separator" }

        // --- Groupe : filtres ---
        div { class: "toolbar-group",
            label { class: "toolbar-switch", title: "Afficher uniquement les images en noir et blanc",
                input {
                    r#type: "checkbox",
                    checked: BLACK_AND_WHITE_ONLY(),
                    onchange: move |e| *BLACK_AND_WHITE_ONLY.write() = e.checked(),
                }
                span { class: "switch-slider" }
                span { class: "switch-label", "N&B" }
            }
            label { class: "toolbar-switch", title: "Afficher uniquement les favoris",
                input {
                    r#type: "checkbox",
                    checked: FAVORITE(),
                    onchange: move |e| *FAVORITE.write() = e.checked(),
                }
                span { class: "switch-slider" }
                span { class: "switch-label", "⭐ Favoris" }
            }
        }

        // Pousse la recherche à droite
        div { class: "toolbar-spacer" }

        input {
            class: "toolbar-search",
            r#type: "text",
            placeholder: "🔍 Rechercher…",
            value: "{saisie}",
            oninput: move |e| saisie.set(e.value()),
        }
    }
}
}
