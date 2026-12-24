use dioxus::prelude::*;
use crate::models::media::MediaFile;
use crate::watcher::*;
use crate::app_state::SELECTED_MEDIA;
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
            if media.has_ai_analysis {

                div {

                    class: "media-card-ai",

                    "🤖"
                }
            }

            if media.favorite {

                div {

                    class: "media-card-favorite",

                    "⭐"
                }
            }

            if let Some(path) =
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

                    "{media.extension} {media.id}"
                }
            }
        }
    }
}