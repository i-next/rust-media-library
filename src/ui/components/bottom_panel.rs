use dioxus::prelude::*;
/*use std::path::Path;*/

use crate::app_state::{AppState, SELECTED_MEDIA};
use crate::database::sqlite;
/*use crate::services::metadata_service::read_image_metadata;
use crate::ui::styles::APP_CSS;*/
use crate::watcher::MEDIA;
use crate::ui::components::meta_data_view::MetadataView;
use crate::ui::components::ai_analyse_result::AiAnalyseResult;
use crate::ui::components::preview_image::PreviewImage;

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

    rsx! {
        div { class: "bottom-panel-row",
            if let Some(media) = &media {
                PreviewImage{media: media.clone()}

                MetadataView { media: media.clone() }

                AiAnalyseResult { media: media.clone() }
            }
        }
    }
}

