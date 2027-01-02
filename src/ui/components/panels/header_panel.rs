use dioxus::prelude::*;
use crate::{app_state::AppState, database::sqlite, watcher::SETTINGS, app_state::{BLACK_AND_WHITE_ONLY, SEARCH_TEXT, VIDEO_FILTER}};
use crate::app_state::FAVORITE;
use crate::database::sqlite::get_setting;
use crate::app_state::LM_STATUS;
use crate::services::lmstudio_service::{self, LmStatus};
use std::time::Duration;
use crate::ui::components::scan_modal::start_folder_scan;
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
    // Adresse du serveur : reprends celle que ton service d'analyse IA utilise déjà.
    // J'utilise 127.0.0.1 plutôt que localhost pour éviter un détour par IPv6.
    const LM_URL: &str = "http://127.0.0.1:1234";

    let mut lm_loading = use_signal(|| None::<String>); // clé du modèle en cours de chargement
    let mut lm_error = use_signal(|| None::<String>);
    // Surveillance : toutes les 5 s tant que ce n'est pas prêt, toutes les 15 s ensuite
    use_future(move || async move {
        loop {
            let status = lmstudio_service::fetch_status(LM_URL).await;
            let calme = matches!(&status, LmStatus::Online { loaded, .. } if !loaded.is_empty());
            *LM_STATUS.write() = Some(status);
            tokio::time::sleep(Duration::from_secs(if calme { 180 } else { 5 })).await;
        }
    });

    // Chargement d'un modèle choisi dans la liste
    let charger = use_callback(move |key: String| {
        if lm_loading().is_some() {
            return;
        }
        lm_error.set(None);
        lm_loading.set(Some(key.clone()));
        spawn(async move {
            if let Err(e) = lmstudio_service::load_model(LM_URL, &key).await {
                eprintln!("LM Studio : {e:#}");
                lm_error.set(Some(format!("{e:#}")));
            }
            lm_loading.set(None);
            *LM_STATUS.write() = Some(lmstudio_service::fetch_status(LM_URL).await);
        });
    });

    let vue = LM_STATUS();
    let en_cours = lm_loading();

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
                            start_folder_scan(pool.clone(), folder.to_string_lossy().to_string());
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
            label { class: "toolbar-switch", title: "Afficher uniquement les vidéos",
                input {
                    r#type: "checkbox",
                    checked: VIDEO_FILTER(),
                    onchange: move |e| *VIDEO_FILTER.write() = e.checked(),
                }
                span { class: "switch-slider" }
                span { class: "switch-label", "🎞️ Vidéos" }
            }
        }
        div { class: "toolbar-separator" }

        div { class: "toolbar-group lm-status",
            if let Some(cle) = en_cours {
                span { class: "lm-badge lm-busy", "⏳ Chargement de {cle}…" }
            } else {
                match vue {
                    None => rsx! { span { class: "lm-badge", "… LM Studio" } },

                    Some(LmStatus::Offline) => rsx! {
                        span {
                            class: "lm-badge lm-off",
                            title: "LM Studio est fermé ou son serveur local n'est pas démarré",
                            "🔴 LM Studio non lancé"
                        }
                    },

                    Some(LmStatus::Error(e)) => rsx! {
                        span { class: "lm-badge lm-off", title: "{e}", "⚠️ LM Studio : {e}" }
                    },

                    Some(LmStatus::Online { loaded, available }) => {
                        if let Some(m) = loaded.first() {
                            let en_plus = loaded.len() - 1;
                            rsx! {
                                span { class: "lm-badge lm-ok", title: "Modèle chargé : {m.key}",
                                    "🟢 {m.name}"
                                    if en_plus > 0 { " (+{en_plus})" }
                                }
                            }
                        } else {
                            rsx! {
                                if let Some(err) = lm_error() {
                                    span { class: "lm-badge lm-off", title: "{err}", "⚠️ Échec du chargement" }
                                }
                                select {
                                    class: "toolbar-select lm-select",
                                    title: "Aucun modèle chargé : choisis celui à charger",
                                    onchange: move |e| {
                                        let key = e.value();
                                        if !key.is_empty() {
                                            charger.call(key);
                                        }
                                    },
                                    option { value: "", selected: true, "🟠 Aucun modèle chargé — choisir…" }
                                    for m in available.iter() {
                                        option { key: "{m.key}", value: "{m.key}", "{m.name}" }
                                    }
                                }
                            }
                        }
                    }
                }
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
