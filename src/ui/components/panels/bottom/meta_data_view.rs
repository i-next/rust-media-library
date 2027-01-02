use dioxus::prelude::*;
use std::path::Path;

use crate::models::media::MediaFile;
use crate::services::metadata_service::read_image_metadata;
use crate::ui::components::panels::bottom::copy_to_folder::CopyToFolder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MetaTab {
    Properties,
    Exif,
    Prompt,
    GPS,
    Copy,
}

impl MetaTab {
    fn label(self) -> &'static str {
        match self {
            MetaTab::Properties => "Propriétés",
            MetaTab::Exif => "Exif",
            MetaTab::Prompt => "Prompt",
            MetaTab::GPS => "GPS",
            MetaTab::Copy => "Copie",
        }
    }
}

/// Clés ComfyUI stockées dans les chunks texte du PNG
fn is_comfy(nom: &str) -> bool {
    matches!(nom.to_lowercase().as_str(), "prompt" | "workflow")
}

/// Remplace NaN / Infinity (hors chaînes) par null pour obtenir du JSON valide
fn sanitize_json(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_str = false;
    let mut esc = false;
    let mut i = 0;
    while i < raw.len() {
        let rest = &raw[i..];
        let c = rest.chars().next().unwrap();
        if in_str {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            out.push(c);
            i += c.len_utf8();
        } else if c == '"' {
            in_str = true;
            out.push(c);
            i += 1;
        } else if rest.starts_with("NaN") {
            out.push_str("null");
            i += 3;
        } else if rest.starts_with("-Infinity") {
            out.push_str("null");
            i += 9;
        } else if rest.starts_with("Infinity") {
            out.push_str("null");
            i += 8;
        } else {
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// Indente le JSON si possible, sinon renvoie le texte brut
fn pretty_json(raw: &str) -> String {
    serde_json::from_str::<serde_json::Value>(&sanitize_json(raw))
        .and_then(|v| serde_json::to_string_pretty(&v))
        .unwrap_or_else(|_| raw.to_string())
}

/// Extrait les textes des nœuds CLIPTextEncode (prompt positif / négatif)
fn comfy_texts(raw: &str) -> Vec<(String, String)> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&sanitize_json(raw)) else {
        return Vec::new();
    };
    let Some(obj) = v.as_object() else {
        return Vec::new();
    };
    let mut ids: Vec<&String> = obj.keys().collect();
    ids.sort_by_key(|k| k.parse::<u64>().unwrap_or(u64::MAX));

    ids.into_iter()
        .filter_map(|id| {
            let node = &obj[id];
            if node["class_type"] != "CLIPTextEncode" {
                return None;
            }
            let text = node["inputs"]["text"].as_str()?;
            if text.trim().is_empty() {
                return None; // négatif vide, on ignore
            }
            let title = node["_meta"]["title"].as_str().unwrap_or("CLIPTextEncode");
            Some((format!("Texte : {title} (nœud {id})"), text.to_string()))
        })
        .collect()
}

#[component]
pub fn MetadataView(media: ReadOnlySignal<MediaFile>) -> Element {
    let mut onglet = use_signal(|| MetaTab::Properties);

    // Ne relance la lecture que si le chemin change
    let path = use_memo(move || media().path.clone());

    let metadata = use_resource(move || async move {
        let p = path();
        tokio::task::spawn_blocking(move || read_image_metadata(Path::new(&p)))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())
    });

    let m = media();
    let resultat = metadata.read();

    // ---------- Préparation des données ----------
    let mut proprietes: Vec<(String, String)> = vec![
        ("Nom".to_string(), m.filename.clone()),
        ("Type".to_string(), m.media_type.clone()),
        ("Extension".to_string(), m.extension.clone()),
    ];
    if let Some(size) = m.file_size {
        proprietes.push(("Taille".to_string(), format!("{:.2} Mo", size as f64 / 1_048_576.0)));
    }
    if let (Some(w), Some(h)) = (m.width, m.height) {
        proprietes.push(("Dimensions".to_string(), format!("{w} × {h}")));
    }
    if let Some(d) = m.duration {
        proprietes.push(("Durée".to_string(), format!("{d:.1} s")));
    }
    if let Some(cat) = &m.category_name {
        proprietes.push(("Catégorie".to_string(), cat.clone()));
    }

    let mut exif: Vec<(String, Vec<(String, String)>)> = Vec::new();
    let mut prompts: Vec<(String, String)> = Vec::new();
    let mut gps: Option<(f64, f64)> = None;
    let mut erreur: Option<String> = None;

    match &*resultat {
        Some(Ok(meta)) => {
            proprietes.push(("Format".to_string(), meta.format.to_string()));
            gps = meta.gps;
            for g in &meta.groups {
                // Le groupe "File" alimente l'onglet Propriétés
                if g.name.eq_ignore_ascii_case("file") {
                    proprietes.extend(g.entries.iter().cloned());
                    continue;
                }
                let mut lignes = Vec::new();
                for (nom, valeur) in &g.entries {
                    if is_comfy(nom) {
                        if nom.eq_ignore_ascii_case("prompt") {
                            prompts.extend(comfy_texts(valeur));
                        }
                        prompts.push((nom.clone(), pretty_json(valeur)));
                    } else {
                        lignes.push((nom.clone(), valeur.clone()));
                    }
                }
                if !lignes.is_empty() {
                    exif.push((g.name.clone(), lignes));
                }
            }
        }
        Some(Err(e)) => erreur = Some(e.clone()),
        None => {}
    }

    // ---------- Onglets non vides uniquement ----------
    let mut tabs = vec![MetaTab::Properties];
    if !exif.is_empty() {
        tabs.push(MetaTab::Exif);
    }
    if !prompts.is_empty() {
        tabs.push(MetaTab::Prompt);
    }
    if gps.is_some() {
        tabs.push(MetaTab::GPS);
    }
    tabs.push(MetaTab::Copy);

    let actif = if tabs.contains(&onglet()) { onglet() } else { tabs[0] };

    rsx! {
        div { class: "center-bottom-panel bottom-panel-element",
            div { class: "exif-tab",
                if tabs.len() > 1 {
                    div { class: "meta-tabs",
                        for tab in tabs.iter().copied() {
                            button {
                                key: "{tab.label()}",
                                class: if tab == actif { "meta-tab active" } else { "meta-tab" },
                                onclick: move |_| onglet.set(tab),
                                "{tab.label()}"
                            }
                        }
                    }
                }

                div { class: "exif-table",
                    match actif {
                        MetaTab::Properties => rsx! {
                            for (i, (nom, valeur)) in proprietes.into_iter().enumerate() {
                                div { key: "{i}", class: "exif-row",
                                    span { class: "exif-name", "{nom}" }
                                    span { class: "exif-value", "{valeur}" }
                                }
                            }
                            if resultat.is_none() {
                                p { "Lecture…" }
                            }
                            if let Some(e) = &erreur {
                                p { "Métadonnées indisponibles : {e}" }
                            }
                        },
                        MetaTab::Exif => rsx! {
                            for (nom_groupe, lignes) in exif {
                                details { key: "{nom_groupe}", open: true,
                                    summary { "{nom_groupe}" }
                                    for (i, (nom, valeur)) in lignes.into_iter().enumerate() {
                                        div { key: "{i}", class: "exif-row",
                                            span { class: "exif-name", "{nom}" }
                                            span { class: "exif-value", "{valeur}" }
                                        }
                                    }
                                }
                            }
                        },
                        MetaTab::Prompt => rsx! {
                            for (nom, contenu) in prompts {
                                details { key: "{nom}", open: nom.starts_with("Texte"),
                                    summary { "{nom}" }
                                    pre { class: "prompt-block", "{contenu}" }
                                }
                            }
                        },
                        MetaTab::GPS => rsx! {
                            if let Some((lat, lon)) = gps {
                                {
                                    // Demi-largeur de la zone affichée, en degrés (0.005 ≈ 1 km de large)
                                    let d = 0.005;
                                    let url = format!(
                                        "https://www.openstreetmap.org/export/embed.html?bbox={:.6}%2C{:.6}%2C{:.6}%2C{:.6}&layer=mapnik&marker={:.6}%2C{:.6}",
                                        lon - d, lat - d, lon + d, lat + d, lat, lon
                                    );
                                    let lien = format!(
                                        "https://www.openstreetmap.org/?mlat={lat:.6}&mlon={lon:.6}#map=16/{lat:.6}/{lon:.6}"
                                    );
                                    rsx! {
                                        div { class: "exif-row",
                                            span { class: "exif-name", "Coordonnées" }
                                            span { class: "exif-value", "{lat:.5}, {lon:.5}" }
                                        }
                                        iframe {
                                            class: "gps-map",
                                            src: "{url}",
                                            title: "Carte OpenStreetMap",
                                            "loading": "lazy",
                                        }
                                        button {
                                            class: "toolbar-button",
                                            onclick: move |_| {
                                                if let Err(e) = open::that(&lien) {
                                                    eprintln!("ouverture du navigateur : {e}");
                                                }
                                            },
                                            "🌍 Ouvrir dans le navigateur"
                                        }
                                    }
                                }
                            }
                        },
                        MetaTab::Copy => rsx! {
                            CopyToFolder { medias: vec![media()] }
                        },
                    }
                }
            }
        }
    }
}