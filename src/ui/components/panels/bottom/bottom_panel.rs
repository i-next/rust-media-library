use dioxus::prelude::*;
/*use std::path::Path;*/

use crate::app_state::{AppState, CHECKED_MEDIA, SELECTED_MEDIA};
use crate::database::sqlite;
use crate::models::media::MediaFile;
use crate::ui::components::panels::bottom::ai_analyse_result::AiAnalyseResult;
use crate::ui::components::panels::bottom::copy_to_folder::CopyToFolder;
use crate::ui::components::panels::bottom::meta_data_view::MetadataView;
use crate::ui::components::panels::bottom::preview_image::PreviewImage;
use crate::watcher::MEDIA;

#[component]
pub fn BottomPanel() -> Element {
    let pool = use_context::<AppState>().pool;

    let detail = use_resource(move || {
        let pool = pool.clone();
        async move {
            MEDIA(); // relit si la table media change
            let id = SELECTED_MEDIA()?; // relit à chaque clic

            sqlite::get_media_by_id(&pool, id)
                .await
                .map_err(|e| eprintln!("détail média : {e}"))
                .ok()
                .flatten()
        }
    });


    let media = detail().flatten();
    let selection: Vec<MediaFile> = CHECKED_MEDIA.read().values().cloned().collect();

    rsx! {
        if !selection.is_empty() {
            div { class: "bottom-panel-row",
                div { class: "batch-copy-panel",
                    CopyToFolder { medias: selection, batch: true }
                }
            }
        } else {
            div { class: "bottom-panel-row",
                if let Some(media) = &media {
                    PreviewImage{media: media.clone()}
    
                    MetadataView { media: media.clone() }
    
                    AiAnalyseResult { media: media.clone() }
                }
            }
        }
    }
}

