use dioxus::prelude::*;
use sqlx::ConnectOptions; 
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
/*use crate::services::library_service;
use crate::ai::models::VisionAnalysis;
use crate::ai::analysis_service::AnalysisService;*/
use crate::ui::styles::APP_CSS;
use crate::ui::components::{top_panel::TopPanel, header_panel::HeaderPanel, bottom_panel::BottomPanel, scan_modal::ScanModal};
use crate::{app_state::AppState, watcher};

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

    watcher::use_surveillance(state.pool.clone());
    
    let mut bottom_height = use_signal(|| 250.0_f64);
    // (position Y de départ, hauteur de départ) pendant un drag
    let mut drag = use_signal(|| None::<(f64, f64)>);
    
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
           /*  class: "main-panel", */
            TopPanel {}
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
        }
        ScanModal {}
    } 
}

