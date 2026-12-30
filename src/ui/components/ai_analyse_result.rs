use dioxus::prelude::*;
/*use serde_json::Value;
use sqlx::SqlitePool;*/

use crate::app_state::AppState;
use crate::database::ai_repository;
use crate::watcher::AI_ANALYSIS;
use crate::ai::analysis_service::AnalysisService;
use crate::models::media::MediaFile;
use crate::watcher::MEDIA;
use crate::database::sqlite;
use crate::ui::components::clean_button::CleanButton;
use std::path::PathBuf;
#[component]
pub fn AiAnalyseResult(
    media: ReadOnlySignal<MediaFile>
) -> Element {
    AI_ANALYSIS();
    let media_id = use_memo(move || media().id.clone());
    let path = use_memo(move || media().path.clone());
    let media_type = use_memo(move || media().media_type.clone());
    let pool = use_context::<AppState>().pool;
    let pool_lecture = pool.clone();
    let pool_fav = pool.clone();
    let mut en_cours = use_signal(|| false);
    let mut erreur = use_signal(|| None::<String>);

    // Relu quand la sélection ou la table ai_analysis change
    let analyse = use_resource(move || {
        let pool = pool_lecture.clone();
        async move {
            AI_ANALYSIS(); // relit quand la table ai_analysis change
            let id = media_id(); // relit quand la sélection change
            match ai_repository::get_analysis_json(&pool, id).await {
                Ok(opt) => opt.and_then(|a| serde_json::to_value(&a).ok()),
                Err(e) => {
                    eprintln!("lecture analyse : {e}");
                    None
                }
            }
        }
    });

    let lancer = move |_| {
        let pool = pool.clone();
        let id = media_id();
        let chemin = path();
        let type_media = media_type();
        spawn(async move {
            en_cours.set(true);
            erreur.set(None);
            if let Err(e) = AnalysisService::reanalyze(&pool, id, &chemin, &type_media).await {
                erreur.set(Some(e.to_string()));
            }
            en_cours.set(false);
        });
    };



    let resultat = analyse.read();

    let Some(opt) = &*resultat else {
        return rsx! { p { "Chargement…" } };
    };
    let Some(v) = opt else {
        return rsx! {
        div { class: "right-bottom-panel bottom-panel-element ai-box",
            button { class: "toolbar-button", disabled: en_cours(), onclick: lancer,
                if en_cours() { "Analyse en cours…" } else { "🤖 Analyser" }
            }
            if let Some(e) = erreur() {
                p { class: "ai-error", "{e}" }
            }
        }
    };
    };
    let description = v["description"].as_str().unwrap_or("");
    let categorie = v["category"].as_str().unwrap_or("-").to_uppercase();

    let tags: Vec<String> = v["tags"]
        .as_array()
        .map(|t| t.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let mut favori = use_signal(|| media().favorite);
    use_effect(move || favori.set(media().favorite));
    let path = media().path;

    rsx! {
        div { class: "right-bottom-panel bottom-panel-element",
            div { class: "ai-box",
                div { class: "ai-row", span { class: "ai-category", "{categorie}" } }
                div { class: "ai-row",
                    button {
                        class: "folder-button",
                        onclick: move |_| {
                            let pool = pool_fav.clone();
                            let id = media().id;
                            let nouveau = !favori();
                            favori.set(nouveau); // affichage immédiat

                            spawn(async move {
                                match sqlite::set_favorite(&pool, id, nouveau).await {
                                    Ok(()) => {
                                        *MEDIA.write() += 1; // rafraîchit grille et panneau de détail
                                    }
                                    Err(e) => {
                                        eprintln!("favori : {e:#}");
                                        favori.set(!nouveau); // annule l'affichage en cas d'échec
                                    }
                                }
                            });
                        },
                        if favori() {
                            "☆ Retirer des favoris"
                        } else {
                            "⭐ Ajouter aux favoris"
                        }
                    }
                }
                div {
                    class: "ai-row",
                    CleanButton {
                        input: PathBuf::from(&path)
                    }
                }
                p { class: "ai-description", "{description}" }
                div { class: "ai-tags",
                    span { class: "ai-label", "Tags: " },
                    for tag in tags {
                        div { key: "{tag}", class: "ai-tag", "{tag}" }
                    }
                }
            }
        }
    }
}
