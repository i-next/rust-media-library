use dioxus::prelude::*;

use crate::models::media::MediaFile;
use crate::ui::components::media_card::MediaCard;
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
    search_text: &str,
    /*tagged_paths: &[String],
    selected_tag: &Option<String>,*/
    favorites_only: bool,
) -> bool {
    MEDIA();
    /*let search =
        search_text.to_lowercase();

    let matches_name =

        search.is_empty()

        ||

        media.filename
            .to_lowercase()
            .contains(&search)

        ||

        media.path
            .to_lowercase()
            .contains(&search)

        ||

        media.extension
            .to_lowercase()
            .contains(&search);*/

    /*let matches_tag =
        tagged_paths.contains(&media.path);*/

    /*let matches_search =
        matches_name || matches_tag;*/

    let matches_favorite =
        !favorites_only
        || media.favorite;

    /*let matches_selected_tag =

        selected_tag.is_none()

        ||

        tagged_paths.contains(
            &media.path
        );*/

    /*matches_search
        &&*/
    matches_favorite
        /*&&
    matches_selected_tag*/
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

                        &props.search_text,

                       /* &props.tagged_paths,

                        &props.selected_tag,*/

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