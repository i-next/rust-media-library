use dioxus::prelude::*;
use crate::app_state::AppState;
use crate::database::sqlite;
use crate::watcher::FOLDERS;
use crate::services::library_service::human_size;



#[component]
pub fn BottomPanelStatistic() -> Element {
    let state = use_context::<AppState>();
    let pool_stats = state.pool.clone();

    let stats = use_resource(move || {
        FOLDERS();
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
            {
                "{stats.total_media}📱, {stats.total_images}🖼️, {stats.total_videos}🎞️, {stats.total_favorites}⭐, {stats.total_tags}🏷️, {human_size(stats.total_size)}📏"
            }
    }
}

