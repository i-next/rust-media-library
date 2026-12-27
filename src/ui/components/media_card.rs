use dioxus::prelude::*;
use crate::models::media::MediaFile;
use crate::watcher::*;
use crate::app_state::{SELECTED_MEDIA, COPY_ROOT, CHECKED_MEDIA};
use crate::services::thumbnails::format_file_size;
use crate::ui::components::image_viewer::{open_viewer, VISIBLE_MEDIA};
#[derive(Props, Clone, PartialEq)]
pub struct MediaCardProps {

    pub media: MediaFile,

    pub selected: bool,

    pub on_select: Callback<MediaFile>,
}

#[component]
pub fn MediaCard(
    props: MediaCardProps,
) -> Element {
    MEDIA();
    AI_ANALYSIS();
    let media =
        props.media.clone();
    let file_size = format_file_size(media.file_size.unwrap_or(0));
    let id = media.id;
    let can_select = use_memo(move || COPY_ROOT.read().is_some());
    let checked = use_memo(move || CHECKED_MEDIA.read().contains_key(&id));
    let media_for_check = media.clone();
    let media_for_open = media.clone();
    rsx! {

        div {

            key: "{media.path}",

            class: if props.selected {
                "media-card media-card-selected"
            } else {
                "media-card"
            },

            onclick: {

                let callback =
                    props.on_select.clone();

                let media =
                    media.clone();

                move |_| {

                    callback.call(
                        media.clone()
                    );
                }
            },

            ondoubleclick: move |_| {
                let ouvert = open_viewer(&media_for_open);
                println!(
                    "double-clic : {} → visionneur ouvert = {ouvert} (images en liste : {})",
                    media_for_open.filename,
                    VISIBLE_MEDIA.peek().len()
                );
                if !ouvert {
                    let _ = open::that(&media_for_open.path);
                }
            },
            class: "media-card-thumbnail",
            div { class: "media-card-badges",
                if media.has_ai_analysis {
                    span { class: "media-card-badge", title: "Analysé par l'IA", "🤖" }
                }
                if media.has_copy {
                    span { class: "media-card-badge", title: "Déjà copié dans un dossier", "📥" }
                }
            }

            if media.favorite {

                div {

                    class: "media-card-favorite",

                    "⭐"
                }
            }

            if let Some(_path) =
                &media.thumbnail_path
            {
                img {
                    src: format!(
                        "http://thumb.localhost/{}",
                        media.thumbnail_path
                            .as_ref()
                            .unwrap()
                    ),
                    onclick: {
                        let id = media.id;
                        move |_| *SELECTED_MEDIA.write() = Some(id)
                    },
                    class: "media-card-image",
                }

            } else {

                div {

                    class: "media-card-image-placeholder",

                    if media.media_type
                        == "image"
                    {
                        "🖼️"
                    } else {
                        "🎬"
                    }
                }
            }

            div {

                class: "media-card-body",

                div {

                    class: "media-card-title",

                    "{media.filename}" 
                }

                div { class: "media-card-meta",
                    if can_select() {
                        input {
                            class: "media-card-check",
                            r#type: "checkbox",
                            checked: checked(),
                            title: "Sélectionner pour la copie",
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| {
                                if e.checked() {
                                    CHECKED_MEDIA.write().insert(id, media_for_check.clone());
                                } else {
                                    CHECKED_MEDIA.write().remove(&id);
                                }
                            },
                        }
                    }
                    span {
                        class: "media-card-extension",

                        "{media.extension} {file_size}"
                    }
                }
            }
        }
    }
}