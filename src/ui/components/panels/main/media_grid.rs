use dioxus::prelude::*;

use crate::models::media::MediaFile;
use crate::ui::components::panels::main::media_card::MediaCard;
use crate::{app_state::AppState, database::sqlite, watcher::*};

#[derive(Props, Clone, PartialEq)]
pub struct MediaGridProps {

    pub medias: Vec<MediaFile>,

    /*pub tagged_paths: Vec<String>,*/

    pub search_text: String,

    /*pub selected_tag: Option<String>,*/

    pub favorites_only: bool,

    pub on_select: Callback<MediaFile>,

    pub selected_media: Option<MediaFile>,

    pub view_mode: String,

}
fn media_matches_filters(
    media: &MediaFile,
    favorites_only: bool,
) -> bool {
    MEDIA();

    let matches_favorite =
        !favorites_only
        || media.favorite;

    matches_favorite
}
#[component]
pub fn MediaGrid(
    props: MediaGridProps,
) -> Element {
    let pool = use_context::<AppState>().pool;
    FOLDERS();
    AI_ANALYSIS();
    let taille_res = use_resource(move || {
        let pool = pool.clone();
        async move {
            SETTINGS(); // relit quand settings change
            sqlite::get_setting(&pool, "thumbnail_size")
            .await
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(256)
        }
    });
    let taille = taille_res().unwrap_or(256);
    rsx! {

        div {
            style: format!(
                "--thumb-size:{taille}px;"
            ),
            class: if props.view_mode == "list" {
                "media-list"
            } else {
                "media-grid"
            },

            for media in props.medias
                .iter()
                .filter(|media| {

                    media_matches_filters(
                        media,

                        props.favorites_only,
                    )
                })
            {

                MediaCard {

                    media:
                        media.clone(),

                    selected:
                        props.selected_media
                            .as_ref()
                            .map(|m| m.path == media.path)
                            .unwrap_or(false),

                    on_select:
                        props.on_select.clone(),
                }
            }
        }
    }
}