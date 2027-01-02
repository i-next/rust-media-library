use dioxus::prelude::*;

use crate::ui::components::panels::main::aside::aside_panel::AsidePanel;
use crate::ui::components::panels::main::thumbnails::Thumbnails;
#[component]
pub fn MainPanel() -> Element {
    rsx! {
        div {
            
            class: "top-panel",
            div {
                class: "aside-top-panel",
                AsidePanel {}
            }
            div {
                class: "main-top-panel",
                Thumbnails{}
            }
            
        }
    }
}