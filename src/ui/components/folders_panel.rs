use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub struct FolderViewModel {
    pub path: String,
    pub enabled: bool,
    pub media_count: i64,
}

#[derive(Props, Clone, PartialEq)]
pub struct FoldersPanelProps {
    pub folders: Vec<FolderViewModel>,

    pub on_toggle: Callback<(String, bool)>,

    pub on_delete: Callback<String>,

    pub on_analyze: Callback<String>,
}

#[component]
pub fn FoldersPanel(
    props: FoldersPanelProps,
) -> Element {

    rsx! {

        div {

            class: "panel-card",

            h3 {
                class: "panel-title",

                "📁 Dossiers"
            }

            div {

                class: "folder-list",

                for folder in &props.folders {

                    div {

                        class: if folder.enabled {
                            "folder-item folder-enabled"
                        } else {
                            "folder-item folder-disabled"
                        },

                        div {

                            class: "folder-header",

                            div {

                                class: "folder-path",

                                "{folder.path}"
                            }
                        }

                        div {

                            class: "folder-count",

                            "{folder.media_count} média(s)"
                        }

                        div {

                            class: "folder-actions",
                            button {

                                class: "folder-button",

                                onclick: {

                                    let callback =
                                        props.on_analyze.clone();

                                    let path =
                                        folder.path.clone();

                                    move |_| {

                                        callback.call(
                                            path.clone()
                                        );
                                    }
                                },

                                "🤖"
                            }
                            button {

                                class: "folder-button",

                                onclick: {

                                    let callback =
                                        props.on_toggle.clone();

                                    let path =
                                        folder.path.clone();

                                    let new_state =
                                        !folder.enabled;

                                    move |_| {

                                        callback.call((
                                            path.clone(),
                                            new_state,
                                        ));
                                    }
                                },

                                if folder.enabled {
                                    "Désactiver"
                                } else {
                                    "Activer"
                                }
                            }

                            button {

                                class: "folder-button",

                                onclick: {

                                    let callback =
                                        props.on_delete.clone();

                                    let path =
                                        folder.path.clone();

                                    move |_| {

                                        callback.call(
                                            path.clone()
                                        );
                                    }
                                },

                                "Supprimer"
                            }
                        }
                    }
                }
            }
        }
    }
}