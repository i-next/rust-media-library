use dioxus::prelude::*;
use crate::app_state::AppState;
use crate::database::sqlite;
use crate::watcher::{FOLDERS, MEDIA};
use crate::services::library_service::human_size;



#[component]
pub fn BottomPanelStatistic() -> Element {
    let state = use_context::<AppState>();
    let pool_stats = state.pool.clone();

    let stats = use_resource(move || {
        FOLDERS();
        MEDIA();
        let pool =
            pool_stats.clone();
        async move {
            sqlite::get_library_stats(&pool)
                .await
                .ok()
        }
    });
    rsx! {
        if let Some(Some(stats)) =  &*stats.read_unchecked()
            {   div { class: "panel-statistic",
                    "{stats.total_media}📱",
                    div { class: "panel-statistic-separator" },
                    "{stats.total_images} 🖼️",
                    div { class: "panel-statistic-separator" },
                    "{stats.total_videos} 🎞️",
                    div { class: "panel-statistic-separator" },
                    "{stats.total_favorites} ⭐",
                    div { class: "panel-statistic-separator" },
                    "{stats.total_tags} 🏷️",
                    div { class: "panel-statistic-separator" },
                    "{human_size(stats.total_size)} 📏",
                }
            }
    }
}

