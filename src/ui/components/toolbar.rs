use dioxus::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub struct CategoryViewModel {

    pub name: String,

    pub count: i64,
}

#[derive(Props, Clone, PartialEq)]
pub struct ToolbarProps {

    pub sort_mode: String,

    pub search_text: String,

    pub show_favorites: bool,

    pub thumbnail_size: i32,

    pub sidebar_width: i32,

    pub details_width: i32,

    pub view_mode: String,

    pub on_sort_change: Callback<String>,

    pub on_search_change: Callback<String>,

    pub on_favorites_toggle: Callback<()>,

    pub on_thumbnail_size_change: Callback<i32>,

    pub on_sidebar_width_change: Callback<i32>,

    pub on_details_width_change: Callback<i32>,

    pub on_view_mode_change: Callback<String>,

    pub categories: Vec<CategoryViewModel>,

    pub selected_categories: Vec<String>,

    pub on_category_toggle:
        Callback<(String,bool)>,
}
#[component]
pub fn Toolbar(
    props: ToolbarProps,
) -> Element {

    rsx! {

        div {

            class: "toolbar",

            div {

                class: "toolbar-row",

                span {
                    "Trier par :"
                }

                select {

                    class: "toolbar-select",

                    value: "{props.sort_mode}",

                    onchange: {

                        let callback =
                            props.on_sort_change.clone();

                        move |evt: FormEvent| {

                            callback.call(
                                evt.value()
                            );
                        }
                    },
                    option {
                        value: "default",
                        "Défaut"
                    }
                    option {
                        value: "name",
                        "Nom"
                    }

                    option {
                        value: "favorite",
                        "Favoris"
                    }

                    option {
                        value: "size",
                        "Taille"
                    }

                    option {
                        value: "duration",
                        "Durée"
                    }

                    option {
                        value: "extension",
                        "Extension"
                    }
                }

                label {

                    class: "toolbar-checkbox",

                    input {

                        r#type: "checkbox",

                        checked:
                            props.show_favorites,

                        onchange: {

                            let callback =
                                props.on_favorites_toggle.clone();

                            move |_evt: FormEvent| {

                                callback.call(());
                            }
                        },
                    }

                    "Favoris uniquement"
                }
            }

            div {

                class: "toolbar-row",

                input {

                    class: "toolbar-search",

                    r#type: "text",

                    placeholder:
                        "🔍 Rechercher...",

                    value:
                        "{props.search_text}",

                    oninput: {

                        let callback =
                            props.on_search_change.clone();

                        move |evt: FormEvent| {

                            callback.call(
                                evt.value()
                            );
                        }
                    },
                }
            }

            details {

                class: "toolbar-categories",

                summary {

                    "🤖 Catégories"
                }

                for category in &props.categories {

                    label {

                        class: "category-filter",

                        input {

                            r#type: "checkbox",

                            checked:
                                props.selected_categories
                                    .contains(
                                        &category.name
                                    ),

                            onchange: {

                                let callback =
                                    props.on_category_toggle
                                        .clone();

                                let name =
                                    category.name.clone();

                                move |event: Event<FormData>| {

                                    callback.call((
                                        name.clone(),
                                        event.checked()
                                    ));
                                }
                            }
                        }

                        "{category.name} ({category.count})"
                    }
                }
            }
            select {

                class: "toolbar-select",

                value: "{props.thumbnail_size}",

                onchange: {

                    let callback =
                        props.on_thumbnail_size_change.clone();

                    move |evt: FormEvent| {

                        if let Ok(size) =
                            evt.value().parse::<i32>()
                        {
                            callback.call(size);
                        }
                    }
                },

                option {
                    value: "140",
                    "Petit"
                }

                option {
                    value: "180",
                    "Moyen"
                }

                option {
                    value: "240",
                    "Grand"
                }

                option {
                    value: "320",
                    "Très grand"
                }
            }

            select {

                class: "toolbar-select",

                value: "{props.sidebar_width}",

                onchange: move |evt: FormEvent| {

                    if let Ok(value) =
                        evt.value().parse::<i32>()
                    {
                        props
                            .on_sidebar_width_change
                            .call(value);
                    }
                },

                option { value:"180", "Sidebar étroite" }
                option { value:"220", "Sidebar normale" }
                option { value:"280", "Sidebar large" }
            }

            select {

                class: "toolbar-select",

                value: "{props.view_mode}",

                onchange: {

                    let callback =
                        props.on_view_mode_change.clone();

                    move |evt: FormEvent| {

                        callback.call(
                            evt.value()
                        );
                    }
                },

                option {
                    value: "grid",
                    "🖼 Grille"
                }

                option {
                    value: "list",
                    "📄 Liste"
                }
            }
        }
    }
}