use dioxus::prelude::*;
use std::path::Path;

use crate::app_state::{AppState, CHECKED_MEDIA, COPY_ROOT, SCAN};
use crate::database::sqlite;
use crate::models::media::MediaFile;
use crate::services::copy_service;
use crate::ui::components::scan_modal::start_scan;
use crate::watcher::MEDIA;

const ROOT_KEY: &str = "copy_destination_root";

fn nom_dossier(chemin: &str) -> String {
    Path::new(chemin)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| chemin.to_string())
}

#[component]
pub fn CopyToFolder(
    medias: ReadOnlySignal<Vec<MediaFile>>,
    #[props(default = false)] batch: bool,
) -> Element {
    let pool = use_context::<AppState>().pool.clone();

    let mut copies_version = use_signal(|| 0u32);
    let mut folders_version = use_signal(|| 0u32);
    let mut message = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut show_new = use_signal(|| false);
    let mut new_name = use_signal(String::new);
    let mut new_error = use_signal(|| None::<String>);

    // Ids des médias ciblés : ne notifie que si la liste change vraiment
    let ids_memo = use_memo(move || medias.read().iter().map(|m| m.id).collect::<Vec<i64>>());

    // Efface le message quand la sélection change
    use_effect(move || {
        let _ = ids_memo();
        message.set(None);
    });

    // Sous-dossiers de la racine
    let subfolders = use_resource(move || {
        let _ = folders_version();
        let r = COPY_ROOT();
        async move {
            match r {
                Some(r) => copy_service::list_subfolders(&r).await.map_err(|e| format!("{e:#}")),
                None => Ok(Vec::new()),
            }
        }
    });

    // Dossiers où TOUS les médias ciblés ont déjà été copiés
    let pool_copies = pool.clone();
    let copies = use_resource(move || {
        let pool = pool_copies.clone();
        let ids = ids_memo();
        let _ = copies_version();
        let _ = MEDIA(); // se met à jour après une copie par lot
        async move {
            sqlite::get_fully_copied_destinations(&pool, &ids)
                .await
                .map_err(|e| format!("{e:#}"))
        }
    });

    // Copie vers un dossier
    let pool_copy = pool.clone();
    let copier = use_callback(move |dest: String| {
        if busy() {
            return;
        }
        let cibles: Vec<MediaFile> = medias();
        if cibles.is_empty() {
            return;
        }
        let pool = pool_copy.clone();

        if batch {
            // Plusieurs médias : popin de progression avec annulation
            let items: Vec<(i64, String)> = cibles.iter().map(|m| (m.id, m.path.clone())).collect();
            let label = dest.clone();
            start_scan("Copie des médias", label, move |reporter| async move {
                copy_service::copy_many(&pool, items, &dest, reporter).await;
            });
        } else {
            // Un seul média : message sous le panneau
            busy.set(true);
            message.set(None);
            let m = cibles[0].clone();
            spawn(async move {
                match copy_service::copy_media(&pool, m.id, &m.path, &dest).await {
                    Ok((cible, true)) => {
                        message.set(Some(format!("✅ Copié : {}", cible.display())));
                        *MEDIA.write() += 1;
                    }
                    Ok((cible, false)) => {
                        message.set(Some(format!("ℹ️ Déjà présent : {}", cible.display())));
                        *MEDIA.write() += 1;
                    }
                    Err(e) => message.set(Some(format!("❌ {e:#}"))),
                }
                copies_version += 1;
                busy.set(false);
            });
        }
    });

    // Choix / changement du dossier racine
    let pool_set = pool.clone();
    let choisir_racine = use_callback(move |_: ()| {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            let dir = dir.to_string_lossy().to_string();
            let pool = pool_set.clone();
            spawn(async move {
                match sqlite::set_setting(&pool, ROOT_KEY, &dir).await {
                    Ok(()) => *COPY_ROOT.write() = Some(dir),
                    Err(e) => message.set(Some(format!("❌ {e:#}"))),
                }
            });
        }
    });

    let close_new = use_callback(move |_: ()| {
        show_new.set(false);
        new_name.set(String::new());
        new_error.set(None);
    });

    // Création d'un sous-dossier (avec ou sans copie)
    let creer = use_callback(move |copier_apres: bool| {
        let Some(racine) = COPY_ROOT() else {
            return;
        };
        let nom = new_name();
        new_error.set(None);

        spawn(async move {
            match copy_service::create_subfolder(&racine, &nom).await {
                Ok(chemin) => {
                    folders_version += 1;
                    close_new.call(());
                    let chemin = chemin.to_string_lossy().to_string();
                    if copier_apres {
                        copier.call(chemin);
                    } else {
                        message.set(Some(format!("📁 Dossier créé : {chemin}")));
                    }
                }
                Err(e) => new_error.set(Some(format!("{e:#}"))),
            }
        });
    });

    // Valeurs d'affichage
    let root_path = COPY_ROOT();
    let nom_racine = root_path.as_deref().map(nom_dossier).unwrap_or_default();
    let deja: Vec<String> = match &*copies.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let nb = medias.read().len();
    let occupe = busy() || SCAN.read().running;

    rsx! {
        div { class: "copy-panel",
            if batch {
                div { class: "copy-batch-header",
                    span { "📋 {nb} média(s) sélectionné(s)" }
                    button {
                        class: "toolbar-button",
                        title: "Décocher tous les médias et revenir à l'affichage normal",
                        onclick: move |_| CHECKED_MEDIA.write().clear(),
                        "✖ Tout désélectionner"
                    }
                }
            }

            if let Some(racine) = &root_path {
                // ---------- Dossier défini : affichage compact ----------
                div { class: "copy-root",
                    span { class: "copy-root-path", title: "{racine}", "📁 {nom_racine}" }
                    button {
                        class: "copy-emoji-btn",
                        title: "Changer le dossier de destination",
                        onclick: move |_| choisir_racine.call(()),
                        "✏️"
                    }
                    button {
                        class: "copy-emoji-btn",
                        title: "Nouveau sous-dossier",
                        onclick: move |_| show_new.set(true),
                        "📁➕"
                    }
                }

                match &*subfolders.read() {
                    None => rsx! { p { class: "copy-small", "Lecture…" } },
                    Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                    Some(Ok(liste)) if liste.is_empty() => rsx! {
                        p { class: "copy-small", "Aucun sous-dossier dans ce dossier." }
                    },
                    Some(Ok(liste)) => rsx! {
                        for (nom, chemin) in liste.iter().cloned() {
                            {
                                let chemin_a_copier = chemin.clone();
                                let fait = deja.contains(&chemin);
                                rsx! {
                                    div { key: "{chemin}", class: "copy-row",
                                        span {
                                            class: if fait { "copy-name copy-name-done" } else { "copy-name" },
                                            title: "{chemin}",
                                            "📁 {nom}"
                                        }
                                        button {
                                            class: "copy-emoji-btn",
                                            title: "Copier ici",
                                            disabled: occupe,
                                            onclick: move |_| copier.call(chemin_a_copier.clone()),
                                            "📥"
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            } else {
                // ---------- Aucun dossier : comportement d'origine ----------
                div { class: "copy-title", "Copier vers un dossier" }
                div { class: "copy-root",
                    span { class: "copy-root-path", "Aucun dossier défini" }
                    button {
                        class: "toolbar-button",
                        onclick: move |_| choisir_racine.call(()),
                        "Choisir…"
                    }
                }
                if !deja.is_empty() {
                    div { class: "copy-subtitle", "Déjà copié dans :" }
                    for d in deja.iter() {
                        div { key: "{d}", class: "copy-used-row", title: "{d}", "✓ {d}" }
                    }
                }
            }

            if let Some(msg) = message() {
                p { class: "copy-message", "{msg}" }
            }

            // ---------- Popin : nouveau sous-dossier ----------
            if show_new() {
                div {
                    class: "copy-modal-backdrop",
                    onclick: move |_| close_new.call(()),
                    div {
                        class: "copy-modal",
                        onclick: move |e| e.stop_propagation(),
                        div { class: "copy-modal-title", "Nouveau sous-dossier" }
                        input {
                            class: "copy-new-input",
                            r#type: "text",
                            placeholder: "Nom du sous-dossier",
                            value: "{new_name}",
                            oninput: move |e| new_name.set(e.value()),
                            onmounted: move |e| {
                                spawn(async move {
                                    let _ = e.set_focus(true).await;
                                });
                            },
                            onkeydown: move |e| match e.key() {
                                Key::Enter => creer.call(false),
                                Key::Escape => close_new.call(()),
                                _ => {}
                            },
                        }
                        if let Some(err) = new_error() {
                            p { class: "copy-modal-error", "{err}" }
                        }
                        div { class: "copy-modal-actions",
                            button {
                                class: "toolbar-button",
                                disabled: new_name().trim().is_empty(),
                                onclick: move |_| creer.call(false),
                                "Créer"
                            }
                            button {
                                class: "toolbar-button copy-primary",
                                disabled: new_name().trim().is_empty() || occupe,
                                title: "Crée le dossier puis y copie les médias",
                                onclick: move |_| creer.call(true),
                                "Créer et copier"
                            }
                        }
                    }
                }
            }
        }
    }
}
