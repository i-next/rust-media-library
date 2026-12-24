use dioxus::prelude::*;

use crate::{
    app_state::{AppState, SELECTED_CATEGORIES},
    database::sqlite,
    watcher::AI_ANALYSIS,
};

#[component]
pub fn CategoriesPanel() -> Element {
    let pool = use_context::<AppState>().pool;

    let categories = use_resource(move || {
        let pool = pool.clone();
        async move {
            AI_ANALYSIS();
            sqlite::get_category_counts(&pool)
                .await
                .map_err(|e| e.to_string())
        }
    });

    rsx! {
        div { class: "panel-card",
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
    }
}