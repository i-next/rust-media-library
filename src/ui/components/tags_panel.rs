use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub struct TagViewModel {

    pub name: String,

    pub count: i64,
}

#[derive(Props, Clone, PartialEq)]
pub struct TagsPanelProps {

    pub tags: Vec<TagViewModel>,

    pub selected_tag: Option<String>,

    pub on_select: Callback<String>,

    pub on_clear: Callback<()>,
}

#[component]
pub fn TagsPanel(
    props: TagsPanelProps,
) -> Element {

    let mut tag_filter =
        use_signal(|| String::new());

    let mut sorted_tags =
        props.tags.clone();

    sorted_tags.sort_by_key(
        |tag| std::cmp::Reverse(tag.count)
    );

    let filter =
        tag_filter()
            .trim()
            .to_lowercase();

    rsx! {

        div {

            class: "panel-card",

            h3 {

                class: "panel-title",

                "🏷️ Tags"
            }

            input {

                class: "tags-search",

                r#type: "text",

                placeholder: "🔍 Rechercher un tag...",

                value: "{tag_filter()}",

                oninput: move |evt| {

                    tag_filter.set(
                        evt.value()
                    );
                },
            }

            div {

                class: "tag-list",

                for tag in sorted_tags
                    .iter()
                    .filter(|tag| {

                        if filter.is_empty() {

                            true

                        } else {

                            tag.name
                                .to_lowercase()
                                .contains(&filter)
                        }
                    })
                    .take(50)
                {

                    div {

                        class: if props.selected_tag.as_ref()
                            == Some(&tag.name)
                        {
                            "tag-item tag-item-selected"
                        } else {
                            "tag-item"
                        },

                        onclick: {

                            let name =
                                tag.name.clone();

                            let callback =
                                props.on_select.clone();

                            move |_| {

                                callback.call(
                                    name.clone()
                                );
                            }
                        },

                        span {

                            class: "tag-name",

                            "{tag.name}"
                        }

                        span {

                            class: "tag-count",

                            "{tag.count}"
                        }
                    }
                }
            }

            button {

                class: "tag-clear-button",

                onclick: move |_| {

                    props.on_clear.call(());
                },

                "Effacer le filtre"
            }
        }
    }
}