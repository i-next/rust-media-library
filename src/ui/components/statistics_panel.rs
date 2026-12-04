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

fn format_file_size(size: u64) -> String {

    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let size_f = size as f64;

    if size_f >= GB {
        format!("{:.2} Go", size_f / GB)
    } else if size_f >= MB {
        format!("{:.2} Mo", size_f / MB)
    } else if size_f >= KB {
        format!("{:.2} Ko", size_f / KB)
    } else {
        format!("{} octets", size)
    }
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