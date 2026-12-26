use dioxus::prelude::*;

use crate::ui::components::thumbnails::Thumbnails;
use crate::ui::components::aside_panel::AsidePanel;
#[component]
pub fn TopPanel() -> Element {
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