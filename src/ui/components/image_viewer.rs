use dioxus::prelude::*;
use std::sync::Arc;

use crate::models::media::MediaFile;

#[derive(Clone, PartialEq)]
pub struct ViewItem {
    pub id: i64,
    pub path: String,
    pub filename: String,
}

#[derive(Clone)]
pub struct ViewerState {
    pub items: Arc<Vec<ViewItem>>, // liste figée à l'ouverture
    pub index: usize,
}

/// Images actuellement affichées dans la grille (mise à jour à chaque rechargement de la liste)
pub static VISIBLE_MEDIA: GlobalSignal<Arc<Vec<ViewItem>>> = Signal::global(|| Arc::new(Vec::new()));
pub static VIEWER: GlobalSignal<Option<ViewerState>> = Signal::global(|| None);

const VIEWABLE: [&str; 6] = ["jpg", "jpeg", "png", "gif", "webp", "bmp"];

fn is_viewable(m: &MediaFile) -> bool {
    let ext = m.extension.trim_start_matches('.').to_ascii_lowercase();
    m.media_type == "image" && VIEWABLE.contains(&ext.as_str())
}

/// À appeler après chaque chargement de la liste de la grille.
pub fn set_visible_media(list: &[MediaFile]) {
    let items: Vec<ViewItem> = list
        .iter()
        .filter(|m| is_viewable(m))
        .map(|m| ViewItem { id: m.id, path: m.path.clone(), filename: m.filename.clone() })
        .collect();
    *VISIBLE_MEDIA.write() = Arc::new(items);
}

/// Ouvre le visionneur. Renvoie false si le média n'est pas pris en charge
/// (l'appelant garde alors l'ancien comportement).
pub fn open_viewer(media: &MediaFile) -> bool {
    if !is_viewable(media) {
        return false;
    }
    let items = (*VISIBLE_MEDIA.peek()).clone();
    let Some(index) = items.iter().position(|i| i.id == media.id) else {
        return false;
    };
    *VIEWER.write() = Some(ViewerState { items, index });
    true
}

fn go(delta: isize) {
    if let Some(s) = VIEWER.write().as_mut() {
        let last = (s.items.len() as isize - 1).max(0);
        s.index = (s.index as isize + delta).clamp(0, last) as usize;
    }
}

fn close() {
    *VIEWER.write() = None;
}

fn media_url(path: &str) -> String {
    format!("http://media.localhost/{}", urlencoding::encode(path))
}

#[component]
pub fn ImageViewer() -> Element {
    let mut zoom = use_signal(|| 1.0f64);
    let mut offset = use_signal(|| (0.0f64, 0.0f64));
    let mut drag = use_signal(|| None::<(f64, f64)>);

    // Nouvelle image : retour à l'affichage ajusté à la fenêtre
    use_effect(move || {
        let _ = VIEWER.read().as_ref().map(|s| s.index);
        zoom.set(1.0);
        offset.set((0.0, 0.0));
        drag.set(None);
    });

    let mut zoom_by = move |f: f64| {
        let z = (zoom() * f).clamp(1.0, 16.0);
        zoom.set(z);
        if z <= 1.0 {
            offset.set((0.0, 0.0));
        }
    };

    let Some(state) = VIEWER() else {
        return rsx! {};
    };

    let n = state.items.len();
    let item = state.items[state.index].clone();
    let src = media_url(&item.path);

    // Précharge les voisines pour une navigation instantanée
    let preload: Vec<String> = [state.index.checked_sub(1), Some(state.index + 1)]
        .into_iter()
        .flatten()
        .filter(|&i| i < n)
        .map(|i| media_url(&state.items[i].path))
        .collect();

    let (ox, oy) = offset();
    let z = zoom();
    let transform = format!("translate({ox}px, {oy}px) scale({z})");
    let cursor = if z > 1.0 {
        if drag().is_some() { "grabbing" } else { "grab" }
    } else {
        "default"
    };
    let pos = state.index + 1;
    let path_systeme = item.path.clone();
    println!("ImageViewer rendu, ouvert = {}", VIEWER.read().is_some());
    rsx! {
        div {
            class: "viewer-backdrop",
            tabindex: "0",
            onmounted: move |e| {
                spawn(async move {
                    let _ = e.set_focus(true).await;
                });
            },
            onkeydown: move |e| match e.key() {
                Key::Escape => close(),
                Key::ArrowLeft => go(-1),
                Key::ArrowRight => go(1),
                Key::Home => go(-100_000),
                Key::End => go(100_000),
                Key::Character(c) if c == "+" || c == "=" => zoom_by(1.25),
                Key::Character(c) if c == "-" => zoom_by(0.8),
                Key::Character(c) if c == "0" => {
                    zoom.set(1.0);
                    offset.set((0.0, 0.0));
                }
                _ => {}
            },

            div { class: "viewer-top",
                span { class: "viewer-title", title: "{item.path}", "{item.filename}" }
                span { class: "viewer-count", "{pos} / {n}" }
                div { class: "viewer-tools",
                    button { class: "viewer-btn", title: "Dézoomer (-)", onclick: move |_| zoom_by(0.8), "➖" }
                    button { class: "viewer-btn", title: "Zoomer (+)", onclick: move |_| zoom_by(1.25), "➕" }
                    button {
                        class: "viewer-btn",
                        title: "Ajuster à la fenêtre (0)",
                        onclick: move |_| {
                            zoom.set(1.0);
                            offset.set((0.0, 0.0));
                        },
                        "⤢"
                    }
                    button {
                        class: "viewer-btn",
                        title: "Ouvrir avec l'application par défaut",
                        onclick: move |_| {
                            if let Err(e) = open::that(&path_systeme) {
                                eprintln!("ouverture : {e}");
                            }
                        },
                        "🗗"
                    }
                    button { class: "viewer-btn", title: "Fermer (Échap)", onclick: move |_| close(), "✖" }
                }
            }

            div {
                class: "viewer-stage",
                onwheel: move |e| {
                    let dy = e.delta().strip_units().y;
                    zoom_by(if dy < 0.0 { 1.15 } else { 1.0 / 1.15 });
                },
                onmousedown: move |e| {
                    if zoom() > 1.0 {
                        let p = e.client_coordinates();
                        drag.set(Some((p.x, p.y)));
                    }
                },
                onmousemove: move |e| {
                    if let Some((lx, ly)) = drag() {
                        let p = e.client_coordinates();
                        let (cx, cy) = offset();
                        offset.set((cx + p.x - lx, cy + p.y - ly));
                        drag.set(Some((p.x, p.y)));
                    }
                },
                onmouseup: move |_| drag.set(None),
                onmouseleave: move |_| drag.set(None),
                ondoubleclick: move |_| {
                    if zoom() > 1.0 {
                        zoom.set(1.0);
                        offset.set((0.0, 0.0));
                    } else {
                        zoom.set(2.5);
                    }
                },

                img {
                    class: "viewer-img",
                    src: "{src}",
                    draggable: "false",
                    style: "transform: {transform}; cursor: {cursor};",
                }

                if n > 1 && state.index > 0 {
                    button {
                        class: "viewer-nav viewer-prev",
                        onclick: move |e| {
                            e.stop_propagation();
                            go(-1);
                        },
                        "‹"
                    }
                }
                if n > 1 && state.index + 1 < n {
                    button {
                        class: "viewer-nav viewer-next",
                        onclick: move |e| {
                            e.stop_propagation();
                            go(1);
                        },
                        "›"
                    }
                }
            }

            for p in preload {
                img { key: "{p}", class: "viewer-preload", src: "{p}" }
            }
        }
    }
}