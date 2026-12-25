use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct StatisticsPanelProps {

    pub total_media: i64,

    pub total_images: i64,

    pub total_videos: i64,

    pub total_favorites: i64,

    pub total_tags: i64,

    pub total_size: i64,
}



#[component]
pub fn StatisticsPanel(
    props: StatisticsPanelProps,
) -> Element {

    rsx! {

        div {

            class: "panel-card",

            h3 {
                class: "panel-title",
                "📊 Statistiques"
            }
            div {

                class: "stats-grid",
                div {

                    class: "stats-item",

                    div {
                        class: "stats-value",

                        "{props.total_media}"
                    }

                    div {
                        class: "stats-label",

                        "Médias"
                    }
                }

                div {

                    class: "stats-item",

                    div {
                        class: "stats-value",

                        "{props.total_images}"
                    }

                    div {
                        class: "stats-label",

                        "Images"
                    }
                }

                div {

                    class: "stats-item",

                    div {
                        class: "stats-value",

                        "{props.total_videos}"
                    }

                    div {
                        class: "stats-label",

                        "Vidéos"
                    }
                }

                div {

                    class: "stats-item",

                    div {
                        class: "stats-value",

                        "{props.total_favorites}"
                    }

                    div {
                        class: "stats-label",

                        "Favoris"
                    }
                
                }
            }
        }
    }
}