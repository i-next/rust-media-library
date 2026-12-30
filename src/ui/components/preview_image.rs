use dioxus::prelude::*;

use crate::models::media::MediaFile;

#[component]
pub fn PreviewImage(
    media: MediaFile
) -> Element {
    let path = if media.media_type == "video" {
        media.thumbnail_path.unwrap_or_default()
    } else {
        media.path
    };
    rsx! {
        div { class: "left-bottom-panel bottom-panel-element",
            img { src: format!("http://thumb.localhost/{}", path) }
        }
    }
}