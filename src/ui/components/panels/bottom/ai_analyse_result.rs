use dioxus::prelude::*;
/*use serde_json::Value;
use sqlx::SqlitePool;*/

use crate::ai::analysis_service::AnalysisService;
use crate::app_state::AppState;
use crate::database::ai_repository;
use crate::database::sqlite;
use crate::models::media::MediaFile;
use crate::ui::components::buttons::change_favorite_button::ChangeFavoriteButton;
use crate::ui::components::buttons::clean_button::CleanButton;
use crate::watcher::AI_ANALYSIS;
use crate::watcher::MEDIA;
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

    let path = media().path;

    let Some(v) = opt else {
        return rsx! {
        div { class: "right-bottom-panel bottom-panel-element ai-box",
            div { class: "ai-row",
                    ChangeFavoriteButton {
                        media: media
                    }
                }
            div { class: "ai-row",
                button { class: "folder-button", disabled: en_cours(), onclick: lancer,
                    if en_cours() { "Analyse en cours…" } else { "🤖 Analyser" }
                }
                if let Some(e) = erreur() {
                    p { class: "ai-error", "{e}" }
                }
            }
            div {
                class: "ai-row",
                CleanButton {
                    input: PathBuf::from(&path)
                }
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



    rsx! {
        div { class: "right-bottom-panel bottom-panel-element",
            div { class: "ai-box",
                div { class: "ai-row", span { class: "ai-category", "{categorie}" } }
                div { class: "ai-row",
                    ChangeFavoriteButton {
                        media: media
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
