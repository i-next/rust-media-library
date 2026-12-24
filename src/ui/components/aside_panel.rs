use dioxus::prelude::*;

/*use crate::{app_state::AppState, database::sqlite};*/
use crate::ui::components::folders_panel::FoldersPanel;
use crate::ui::components::categories_panel::CategoriesPanel;
/*use crate::ai::analysis_service::AnalysisService;
use crate::ai::models::VisionAnalysis;
use crate::models::media::MediaFile;*/
#[derive(Clone, Copy, PartialEq)]
enum AsideTab {
    Dossiers,
    Categories,
    Filtre,
}

impl AsideTab {
    const ALL: [AsideTab; 3] = [AsideTab::Dossiers, AsideTab::Categories, AsideTab::Filtre];

    fn label(self) -> &'static str {
        match self {
            AsideTab::Dossiers => "📁 Dossiers",
            AsideTab::Categories => "📑 Categories",
            AsideTab::Filtre => "🏷️ Tags",
        }
    }
}

#[component]
pub fn AsidePanel() -> Element {
    let mut active = use_signal(|| AsideTab::Dossiers);

    rsx! {
        div { class: "aside-tabs",
            // barre d'onglets verticale
            div { class: "tab-strip",
                for tab in AsideTab::ALL {
                    button {
                        key: "{tab.label()}",
                        class: if active() == tab { "tab active" } else { "tab" },
                        onclick: move |_| active.set(tab),
                        "{tab.label()}"
                    }
                }
            }

            // zone de contenu
            div { class: "tab-content",
               /*  div { class: "tab-title", "{active().label()}" } */
                div { class: "tab-body",
                    match active() {
                        AsideTab::Dossiers => rsx! { 
                            FoldersPanel{}                           
                        },
                        AsideTab::Categories => rsx! { CategoriesPanel{} },
                        AsideTab::Filtre => rsx! { div { "filtres du catalogue..." } },
                    }
                }
            }
        }
    }
}