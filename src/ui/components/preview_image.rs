use dioxus::prelude::*;

use crate::models::media::MediaFile;

#[component]
pub fn PreviewImage(
    media: MediaFile
) -> Element {
    rsx! {
        div { class: "left-bottom-panel bottom-panel-element",
            img { src: format!("http://thumb.localhost/{}", media.path) }
        }
    }
}