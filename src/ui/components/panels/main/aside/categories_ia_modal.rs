use dioxus::prelude::*;
use crate::app_state::AppState;
use crate::database::sqlite;
use crate::database::sqlite::CategoryCount;
use crate::watcher::AI_ANALYSIS;
use crate::services::ai_service::{CategoryMerge, analyze_category_duplicates, CategoryForAI};

#[derive(Props, Clone, PartialEq)]
pub struct ModalProps {
    /// Texte du bouton qui ouvre la modale
    pub label: String,
    /// Titre optionnel de la modale
    #[props(optional)]
    pub title: Option<String>,

    pub data: Resource<Result<Vec<CategoryCount>, String>>,
}

#[component]
pub fn Modal(props: ModalProps) -> Element {
    let mut is_open = use_signal(|| false);
    let pool = use_context::<AppState>().pool;
    let pool_category_ia = pool.clone();
    let pool_all_categories = pool.clone();
    let categories = use_resource(move || {
        let pool = pool.clone();
        async move {
            AI_ANALYSIS();
            sqlite::get_category_counts(&pool)
                .await
                .map_err(|e| e.to_string())
        }
    });
    let mut merge_proposals =
        use_signal(Vec::<CategoryMerge>::new);
    println!("{:?}",merge_proposals);
    let mut ai_loading = use_signal(|| false);

    let mut ai_error =
        use_signal(|| None::<String>);
    let mut ai_analysis_done = use_signal(|| false);
    let mut merge_loading = use_signal(|| false);
    rsx! {
        button {
            class: "folder-ia-button",
            onclick: move |_| is_open.set(true),
            "{props.label}"
        }

        if is_open() {
            div {
                class: "modal-backdrop",
                onclick: move |_| is_open.set(false),

                div {
                    class: "modal-content",
                    role: "dialog",
                    aria_modal: "true",
                    onclick: move |evt| evt.stop_propagation(),

                    // En-tête
                    div {
                        class: "modal-header",
                        if let Some(title) = &props.title {
                            h2 { class: "modal-title", "{title}" }
                        }
                        button {
                            class: "modal-close",
                            aria_label: "Fermer",
                            onclick: move |_| is_open.set(false),
                            "✕"
                        }
                    }

                    // Corps
                    div {
                        class: "modal-body",

                        // Analyse IA en cours
                        if ai_loading() {
                            div {
                                class: "modal-loading",
                                "Analyse des catégories en cours..."
                            }
                        }
                        // Erreur IA
                        else if let Some(error) = ai_error() {
                            div {
                                class: "modal-error",
                                "Erreur IA : {error}"
                            }
                        }
                        // Résultats de l'analyse IA
                        else if ai_analysis_done() {
                            div {
                                class: "mt-3",

                                h3 {
                                    "Résultats de l'analyse IA"
                                }

                                if merge_proposals().is_empty() {
                                    p {
                                        class: "modal-empty",
                                        "Aucune catégorie similaire détectée."
                                    }
                                } else {
                                    p {
                                        "{merge_proposals().len()} fusion(s) proposée(s)"
                                    }

                                    table {
                                        class: "category-table",

                                        thead {
                                            tr {
                                                th { "ID source" }
                                                th { "Catégorie source" }
                                                th { "ID cible" }
                                                th { "Catégorie cible" }
                                                th {"Action"}
                                            }
                                        }

                                        tbody {
                                            for proposal in merge_proposals().iter() {
                                                tr {
                                                    key: "{proposal.old_id}",

                                                    td { "{proposal.old_id}" }
                                                    td { "{proposal.old_name}" }
                                                    td { "{proposal.target_id}" }
                                                    td { "{proposal.target_name}" }

                                                    td {
                                                        button {
                                                            class: "btn btn-primary",
                                                            disabled: merge_loading(),

                                                            onclick: {
                                                                let pool = pool_category_ia.clone();
                                                                let old_id = proposal.old_id;
                                                                let target_id = proposal.target_id;

                                                                move |_| {
                                                                    let pool = pool.clone();

                                                                    spawn(async move {
                                                                        merge_loading.set(true);

                                                                        match sqlite::merge_category(
                                                                            &pool,
                                                                            old_id,
                                                                            target_id,
                                                                        ).await {
                                                                            Ok(()) => {
                                                                                merge_proposals.with_mut(|items| {
                                                                                    items.retain(|p| p.old_id != old_id);
                                                                                });
                                                                            }

                                                                            Err(e) => {
                                                                                ai_error.set(Some(e.to_string()));
                                                                            }
                                                                        }

                                                                        merge_loading.set(false);
                                                                    });
                                                                }
                                                            },

                                                            "Fusionner"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // Affichage initial des catégories
                        else {
                            match &*props.data.read_unchecked() {

                                None => rsx! {
                                    p {
                                        class: "modal-loading",
                                        "Chargement des catégories…"
                                    }
                                },

                                Some(Err(e)) => rsx! {
                                    p {
                                        class: "modal-error",
                                        "Erreur : {e}"
                                    }
                                },

                                Some(Ok(cats)) if cats.is_empty() => rsx! {
                                    p {
                                        class: "modal-empty",
                                        "Aucune catégorie à optimiser."
                                    }
                                },

                                Some(Ok(cats)) => rsx! {
                                    table {
                                        class: "category-table",

                                        thead {
                                            tr {
                                                th { "Catégorie" }
                                                th {
                                                    class: "col-count",
                                                    "Médias"
                                                }
                                            }
                                        }

                                        tbody {
                                            for cat in cats {
                                                tr {
                                                    key: "{cat.id}",

                                                    td { "{cat.name}" }

                                                    td {
                                                        class: "col-count",
                                                        "{cat.count}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                            }
                        }
                    }

                    // Pied de page avec actions
                    div {
                        class: "modal-footer",

                        button {
                            class: "btn btn-secondary",

                            onclick: move |_| {
                                is_open.set(false);
                            },

                            "Annuler"
                        }
                        if ai_analysis_done() && !merge_proposals().is_empty() {
                            button {
                                class: "btn btn-primary",
                                disabled: merge_loading(),

                                onclick: {
                                    let pool = pool_all_categories.clone();

                                    move |_| {
                                        let pool = pool.clone();

                                        let proposals: Vec<(i64, i64)> =
                                            merge_proposals()
                                                .iter()
                                                .map(|p| (p.old_id, p.target_id))
                                                .collect();

                                        spawn(async move {
                                            merge_loading.set(true);

                                            match sqlite::merge_all_categories(
                                                &pool,
                                                &proposals,
                                            ).await {
                                                Ok(()) => {
                                                    merge_proposals.set(Vec::new());
                                                }

                                                Err(e) => {
                                                    ai_error.set(Some(e.to_string()));
                                                }
                                            }

                                            merge_loading.set(false);
                                        });
                                    }
                                },

                                "Tout fusionner"
                            }
                        }
                        button {
                            class: "btn btn-primary",
                            disabled: ai_loading() || ai_analysis_done(),

                            onclick: move |_| {
                                ai_analysis_done.set(false);
                                merge_proposals.set(Vec::new());

                                let Some(Ok(category_list)) =
                                    categories.read().as_ref().cloned()
                                else {
                                    ai_error.set(Some(
                                        "Impossible de récupérer les catégories".to_string()
                                    ));
                                    return;
                                };

                                spawn(async move {
                                    ai_loading.set(true);
                                    ai_error.set(None);

                                    let categories_for_ai: Vec<CategoryForAI> =
                                        category_list
                                            .iter()
                                            .map(|c| CategoryForAI {
                                                id: c.id,
                                                name: c.name.clone(),
                                                media_count: c.count,
                                            })
                                            .collect();

                                    let result =
                                        analyze_category_duplicates(
                                            &categories_for_ai
                                        ).await;

                                    match result {
                                        Ok(merges) => {
                                            println!(
                                                "Propositions IA : {:#?}",
                                                merges
                                            );

                                            merge_proposals.set(merges);
                                            ai_analysis_done.set(true);
                                        }

                                        Err(e) => {
                                            ai_error.set(Some(e));
                                            ai_analysis_done.set(false);
                                        }
                                    }

                                    ai_loading.set(false);
                                });
                            },

                            if ai_loading() {
                                "Analyse en cours..."
                            } else if ai_analysis_done() {
                                "Analyse terminée"
                            } else {
                                "Envoyer pour analyse IA"
                            }
                        }
                    }
                }
            }
        }
    }
}