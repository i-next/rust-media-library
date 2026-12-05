use dioxus::prelude::*;

use crate::models::media::MediaFile;

use crate::ai::models::VisionAnalysis;


#[derive(Props, Clone, PartialEq)]
pub struct DetailsPanelProps {

    pub media: Option<MediaFile>,

    pub media_tags: Vec<String>,

    pub all_tags: Vec<String>,

    pub on_toggle_favorite: Callback<String>,

    pub on_add_tag: Callback<String>,

    pub on_assign_tag: Callback<String>,

    pub on_remove_tag: Callback<String>,

    pub ai_description: Option<String>,

    pub ai_loading: bool,

    pub on_analyze: Callback<()>,

    pub ai_analysis:
        Option<VisionAnalysis>,

    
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
pub fn DetailsPanel(
    props: DetailsPanelProps,
) -> Element {
    let mut new_tag =
        use_signal(String::new);

    let mut selected_tag =
        use_signal(String::new);
    //remove mut
    let _ai_result =
        use_signal(|| None::<VisionAnalysis>);
    //remove mut
    let _ai_analysis =
    use_signal(|| None::<VisionAnalysis>);
    //remove mut
    let _ai_loading =
        use_signal(|| false);
    //remove mut
    let _ai_error =
        use_signal(|| None::<String>);
    
    rsx! {
        
        div {
            class: "details-panel",
            h2 {
                "Détails"
            }
            

            if let Some(media) =
                &props.media
            {

                h3 {
                    class: "details-title",
                    if media.favorite {
                        "⭐ "
                    }
                    
                    "{media.filename}"
                }
                button {

                    onclick: {

                        let path =
                            media.path.clone();

                        let callback =
                            props.on_toggle_favorite.clone();

                        move |_| {

                            callback.call(
                                path.clone()
                            );
                        }
                    },

                    class: "details-button",

                    if media.favorite {

                        "⭐ Retirer des favoris"

                    } else {

                        "☆ Ajouter aux favoris"
                    }
                }

                p {

                    strong {
                        "Type :"
                    }

                    " "

                    "{media.media_type}"
                }

                p {

                    strong {
                        "Extension :"
                    }

                    " "

                    "{media.extension}"
                }

                p {

                    strong {
                        "Chemin :"
                    }
                }

                p {

                    class: "details-path",

                    "{media.path}"
                }

                p {
                    strong {
                        "Taille :"
                    }

                    " "

                    if let Some(size) =
                        media.file_size
                    {
                        "{format_file_size(size)}"
                    } else {
                        "Inconnue"
                    }
                }

                p {
                    strong {
                        "Dimensions :"
                    }

                    " "

                    if let (Some(w), Some(h)) =
                        (media.width, media.height)
                    {
                        "{w} × {h}"
                    } else {
                        "-"
                    }
                }
                hr {}

                h3 {
                    "🏷️ Tags"
                }
                input {

                    value: "{new_tag()}",

                    placeholder: "Nouveau tag",

                    oninput: move |evt| {
                        new_tag.set(
                            evt.value()
                        );
                    }
                }

                button {

                    onclick: {

                        let callback =
                            props.on_add_tag.clone();

                        move |_| {

                            let tag =
                                new_tag();

                            if !tag.trim().is_empty() {

                                callback.call(
                                    tag.clone()
                                );

                                new_tag.set(
                                    String::new()
                                );
                            }
                        }
                    },

                    "➕ Créer"
                }

                select {

                    onchange: move |evt| {

                        selected_tag.set(
                            evt.value()
                        );
                    },

                    option {
                        value: "",
                        "-- Tag existant --"
                    }

                    for tag in &props.all_tags {

                        option {

                            value: "{tag}",

                            "{tag}"
                        }
                    }
                }

                button {

                    onclick: {

                        let callback =
                            props.on_assign_tag.clone();

                        move |_| {

                            let tag =
                                selected_tag();

                            if !tag.is_empty() {

                                callback.call(
                                    tag.clone()
                                );
                            }
                        }
                    },

                    "🔗 Associer"
                }

                if props.media_tags.is_empty() {

                    p {
                        class: "details-meta",
                        "Aucun tag"
                    }

                } else {

                    div {

                        class: "details-tags-container",

                        for tag in &props.media_tags {

                            div {

                                class: "details-tags",

                                span {
                                    class: "tag-badge",
                                    "{tag}"
                                }

                                button {

                                    onclick: {
                                        let tag =
                                            tag.clone();

                                        let callback =
                                            props.on_remove_tag.clone();

                                        move |_| {

                                            callback.call(
                                                tag.clone()
                                            );
                                        }
                                    },

                                    "❌"
                                }
                            }
                        }
                    }
                }

            div {

                class: "details-section",

                h3 {

                    class: "details-subtitle",

                    "🤖 Analyse IA"
                }

                button {

                    class: "details-button",

                    disabled: props.ai_loading,

                    onclick: move |_| {

                        props.on_analyze.call(());
                    },

                    if props.ai_loading {
                        "⏳ Analyse en cours..."
                    } else {
                        "🤖 Analyser IA"
                    }
                }

                

            if let Some(data_uri) =
                &media.thumbnail_data
            {
                img {
                    class: "details-preview",
                    src: "{data_uri}",
                }
            
            }
            else {

                p {
                    "Sélectionne une miniature."
                }
            }
        }

        if props.ai_analysis.is_some() {
            
            p {
                "✅ Analyse IA présente"
            }
        }

        if let Some(analysis) =
                    &props.ai_analysis
                {
                     
                    h3 {

                        class:
                            "details-subtitle",

                        "🤖 Analyse IA"
                    }

                    div {

                        class: "ai-result",

                        p {

                            strong {
                                "Description"
                            }
                        }

                        p {

                            "{analysis.description}"
                        }

                        p {

                            strong {
                                "Catégorie"
                            }
                        }

                        if let Some(category) =
                            &analysis.category
                        {
                            p {
                                {format!("Catégorie : {}", category)}
                            }
                        }

                        if analysis.black_and_white {

                            p {
                                "⚫ Image noir et blanc"
                            }

                        } else {

                            p {
                                "🎨 Image couleur"
                            }
                        }

                        p {

                            strong {
                                "Tags"
                            }
                        }

                        div {

                            class:
                                "details-tags-container",

                            for tag in &analysis.tags {

                                div {

                                    class:
                                        "details-tags",

                                    "{tag}"
                                }
                            }
                        }
                    }
                }
            }
    }
}   
}
