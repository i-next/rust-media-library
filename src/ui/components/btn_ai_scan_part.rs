use dioxus::prelude::*;

use crate::app_state::{AppState, SCAN};
use crate::models::folder::WatchedFolder;
use crate::ui::components::scan_modal::start_ai_scan;
const AI_BATCH_LIMIT: i64 = 100;
/// 🚀 : analyse au plus 100 médias sans analyse
#[component]
pub fn ButtonAiScanPart(folder: WatchedFolder) -> Element {
    let pool = use_context::<AppState>().pool.clone();
    let folder_id = folder.id;
    let label = folder.path.clone();

    rsx! {
        button {
            class: if folder.unanalyzed_count > 0 {
                "folder-button folder-button-warning"
            } else {
                "folder-button folder-button-disabled"
            },
            title: format!(
                "{} média(s) sans analyse IA — analyse les {AI_BATCH_LIMIT} premiers",
                folder.unanalyzed_count
            ),
            disabled: folder.unanalyzed_count == 0 || SCAN.read().running,
            onclick: move |_| {
                start_ai_scan(pool.clone(), folder_id, label.clone(), Some(AI_BATCH_LIMIT))
            },
            "🚀 {folder.unanalyzed_count}"
        }
    }
}

/// 🤖 : analyse tous les médias sans analyse du dossier
#[component]
pub fn ButtonAiScanAll(folder: WatchedFolder) -> Element {
    let pool = use_context::<AppState>().pool.clone();
    let folder_id = folder.id;
    let label = folder.path.clone();

    rsx! {
        button {
            class: "folder-button",
            title: format!("Analyser les {} média(s) sans analyse IA", folder.unanalyzed_count),
            disabled: folder.unanalyzed_count == 0 || SCAN.read().running,
            onclick: move |_| start_ai_scan(pool.clone(), folder_id, label.clone(), None),
            "🤖"
        }
    }
}