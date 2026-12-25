use dioxus::prelude::*;
use crate::models::media::MediaFile;
use crate::watcher::*;
use crate::app_state::SELECTED_MEDIA;
use crate::services::thumbnails::format_file_size;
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

            ondoubleclick: {

                let path =
                    media.path.clone();

                move |_| {

                    let _ =
                        open::that(
                            path.clone()
                        );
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
            /*if media.has_ai_analysis {

                div {

                    class: "media-card-ai",

                    "🤖"
                }
            }*/

            if media.favorite {

                div {

                    class: "media-card-favorite",

                    "⭐"
                }
            }
            /*if media.has_copy {
                span { class: "<media-card-ai>", title: "Déjà copié dans un dossier", "📥" }
            }*/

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

                div {

                    class: "media-card-extension",

                    "{media.extension} {file_size}"
                }
            }
        }
    }
}