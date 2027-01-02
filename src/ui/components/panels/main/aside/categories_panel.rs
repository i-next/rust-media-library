use dioxus::prelude::*;

use crate::{
    app_state::{AppState, SELECTED_CATEGORIES},
    database::sqlite,
    watcher::*,
};
use crate::ui::components::panels::main::aside::categories_ia_modal::Modal;

#[component]
pub fn CategoriesPanel() -> Element {
    let pool = use_context::<AppState>().pool;

    let categories = use_resource(move || {
        let pool = pool.clone();
        async move {
            AI_ANALYSIS();
            FOLDERS();
            MEDIA();
            sqlite::get_category_counts(&pool)
                .await
                .map_err(|e| e.to_string())
        }
    });
    let show_modal = use_signal(|| false);
    let aucune = matches!(&*categories.read(), Some(Ok(liste)) if liste.is_empty());
    let filtre_actif = !SELECTED_CATEGORIES.read().is_empty();
    rsx! {
         if !aucune || filtre_actif {
            Modal {
                label: "Optimisation",
                title: "Optimisation des catégories",
                data: categories
            }
            div {
                class: "panel-card",
                if !SELECTED_CATEGORIES.read().is_empty() {
                    button {
                        class: "toolbar-button",
                        onclick: move |_| SELECTED_CATEGORIES.write().clear(),
                        "Tout afficher"
                    }
                }

                match &*categories.read() {
                    None => rsx! { p { "Chargement…" } },
                    Some(Err(e)) => rsx! { p { "Erreur : {e}" } },
                    Some(Ok(liste)) => rsx! {
                        for cat in liste.iter() {
                            {
                                let id = cat.id;
                                let coche = SELECTED_CATEGORIES.read().contains(&id);
                                rsx! {
                                    div {
                                        class: "folder-list",
                                        label { key: "{id}", class: "cat-row",
                                            input {
                                                class: "small",
                                                r#type: "checkbox",
                                                checked: coche,
                                                onchange: move |e| {
                                                    if e.checked() {
                                                        SELECTED_CATEGORIES.write().insert(id);
                                                    } else {
                                                        SELECTED_CATEGORIES.write().remove(&id);
                                                    }
                                                },
                                            }
                                            span { class: "cat-name", "{cat.name}" }
                                            span { class: "cat-count", "({cat.count})" }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }else{
             div {
                class: "panel-card",
                "Aucune catégorie"
            }
         }
    }
}