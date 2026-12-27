/*use dioxus::html::a::border_bottom_width;*/
use dioxus::prelude::*;

/*use crate::services::library_service;*/
use crate::{database::sqlite};
use crate::ui::components::media_grid::MediaGrid;
use crate::ui::components::image_viewer;
use crate::database::ai_repository;
use crate::ai::models::VisionAnalysis;
/*use crate::ai::analysis_service::AnalysisService;*/
use crate::{app_state::AppState, watcher::*};
use crate::app_state::{SELECTED_CATEGORIES, SEARCH_TEXT, BLACK_AND_WHITE_ONLY, FAVORITE};

#[component]
pub fn Thumbnails() -> Element {
    let state = use_context::<AppState>();
    let search_text = use_signal(String::new);
    use crate::models::media::MediaFile;
    let selected_media = use_signal(|| None::<MediaFile>);
    let pool = state.pool.clone();
    let pool_for_medias = pool.clone();
    /*let pool_for_tag_search = pool.clone();
    let selected_tag = use_signal(|| None::<String>);*/
    let show_favorites = use_signal(|| false);
    let current_analysis = use_signal(|| None::<VisionAnalysis>);
    let view_mode = use_signal(|| "grid".to_string());

    let medias = use_resource(move || {
        let pool = pool_for_medias.clone();
        FOLDERS();
        AI_ANALYSIS();
        let mut ids: Vec<i64> = SELECTED_CATEGORIES.read().iter().copied().collect();
        ids.sort_unstable(); // ordre stable
        let _ = BLACK_AND_WHITE_ONLY();
        let _ = FAVORITE();
        let _ = SEARCH_TEXT();
        SETTINGS();
        async move {
            MEDIA();
            let result = sqlite::get_visible_media(&pool, &ids)
                .await
                .map_err(|e| format!("{e:#}"));
            if let Ok(list) = &result {
                image_viewer::set_visible_media(list);
            }
            result
        }
    });

    let medias_sorted: Vec<MediaFile> = match &*medias.read_unchecked() {
        Some(Ok(list)) => list.clone(),
        _ => Vec::new(),
    };
    let medias_filtered = medias_sorted.clone();


    let select_media =
        Callback::new({

            let mut selected_media =
                selected_media;

            let current_analysis =
                current_analysis;
            
            let pool =
                pool.clone();

            move |media: MediaFile| {

                selected_media.set(
                    Some(media.clone())
                );

                let pool =
                    pool.clone();
                let mut analysis_signal =
                    current_analysis;
                spawn(async move {

                    match ai_repository::get_analysis_json(
                        &pool,
                        media.id,
                    )
                    .await
                    {
                        
                        Ok(result) => {
                            
                            analysis_signal.set(
                                result
                            );
                            println!("Analyse injectée dans le signal");
                        }

                        Err(error) => {

                            eprintln!(
                                "Erreur analyse IA : {}",
                                error
                            );

                            analysis_signal.set(
                                None
                            );
                        }
                    }
                });
            }
        });



    /*let tag_matches = use_resource(move || {

        let pool =
            pool_for_tag_search.clone();

        let selected =
            selected_tag();

        async move {

            match selected {

                Some(tag) => {

                    sqlite::search_media_paths_by_tag(
                        &pool,
                        &tag,
                    )
                    .await
                    .unwrap_or_default()
                }

                None => Vec::<String>::new(),
            }
        }
    });

    let tagged_paths =
        tag_matches
            .read_unchecked()
            .as_ref()
            .cloned()
            .unwrap_or_default();*/

    rsx! {
        div {
        match &*medias.read_unchecked() {
            None => rsx! { p { "Chargement..." } },
            Some(Err(e)) => rsx! { p { class: "error", "Erreur : {e}" } },
            Some(Ok(list)) if list.is_empty() => rsx! {
                p { "Aucun média pour ce filtre." }
            },
            Some(Ok(_)) => rsx! {
                MediaGrid {
                    medias: medias_filtered.clone(),
                    /*tagged_paths: tagged_paths.clone(),*/
                    search_text: search_text(),
                    /*selected_tag: selected_tag(),*/
                    favorites_only: show_favorites(),
                    selected_media: selected_media(),
                    on_select: select_media,
                    view_mode: view_mode(),
                }
            },
        }
    }
    }
}
