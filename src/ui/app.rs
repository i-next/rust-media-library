use crate::database::sqlite;
use crate::ui::components::panels::bottom::bottom_panel::BottomPanel;
use crate::ui::components::panels::bottom::bottom_panel_statistic::BottomPanelStatistic;
use crate::ui::components::panels::main::main_panel::MainPanel;
use crate::ui::components::panels::header_panel::HeaderPanel;
use crate::ui::components::{image_viewer::ImageViewer, scan_modal::ScanModal};
use crate::ui::styles::APP_CSS;
use crate::{app_state::{AppState, COPY_ROOT}, watcher};
use dioxus::prelude::*;
use sqlx::ConnectOptions;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use crate::services::folder_access;
#[component]
pub fn App() -> Element {
     
   let state = use_context_provider(|| {
        let options = SqliteConnectOptions::new()
            .filename("storage/library.db") // garde ton chemin actuel
            .disable_statement_logging();

        AppState {
            pool: SqlitePool::connect_lazy_with(options),
        }
    });
    let pool_boot = state.pool.clone();
    use_future(move || {
        let pool = pool_boot.clone();
        async move {
            let root = sqlite::get_setting(&pool, "copy_destination_root")
                .await
                .filter(|s| !s.is_empty());
            *COPY_ROOT.write() = root;
        }
    });
    watcher::use_surveillance(state.pool.clone());
    
    let mut bottom_height = use_signal(|| 250.0_f64);
    // (position Y de départ, hauteur de départ) pendant un drag
    let mut drag = use_signal(|| None::<(f64, f64)>);

    let pool_watch = state.pool.clone();
    use_future(move || {
        let pool = pool_watch.clone();
        async move {
            let mut previous = folder_access::accessible_folder_ids(&pool, false).await.ok();
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(15)).await;
                if let Ok(ids) = folder_access::accessible_folder_ids(&pool, true).await {
                    if previous.as_ref().is_some_and(|p| *p != ids) {
                        *watcher::MEDIA.write() += 1;   // grille
                        *watcher::FOLDERS.write() += 1; // panneau des dossiers et statistiques
                    }
                    previous = Some(ids);
                }
            }
        }
    });

    rsx! {

       document::Style {
            {APP_CSS.as_str()}
        }

        div {
            
            class: if drag().is_some() { "main-panel dragging" } else { "main-panel" },
            onmousemove: move |e| {
                if let Some((start_y, start_h)) = drag() {
                    let y = e.client_coordinates().y;
                    // monter la souris agrandit le panneau du bas
                    bottom_height.set((start_h + (start_y - y)).max(100.0));
                }
            },
            onmouseup: move |_| drag.set(None),
            onmouseleave: move |_| drag.set(None),
            div { 
                class: "header-panel",
                HeaderPanel {} 
            }
            MainPanel {}
            div {
                class: "splitter",
                onmousedown: move |e| {
                    e.prevent_default();
                    drag.set(Some((e.client_coordinates().y, bottom_height())));
                },
            }
            div {
                class: "bottom-panel",
                style: "height: {bottom_height}px;",
                BottomPanel {}
            }
            div{
                class: "bottom-state-panel",
                BottomPanelStatistic {}
            }
        }
        ScanModal {}
        ImageViewer {}
    } 
}

