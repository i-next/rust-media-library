use dioxus::prelude::*;
use sqlx::SqlitePool;
use std::time::Duration;

use crate::app_state::SCAN;
use crate::database::sqlite;
use crate::services::library_service;
use crate::services::scan_progress::{ScanReporter, ScanState};
use crate::watcher::MEDIA;

/// À appeler depuis un gestionnaire d'événement (dans le runtime Dioxus).
pub fn start_folder_scan(pool: SqlitePool, folder: String) {
    if SCAN.peek().running {
        return;
    }
    let (reporter, mut rx, cancel) = ScanReporter::new();

    *SCAN.write() = ScanState {
        open: true,
        running: true,
        title: "Ajout du dossier".to_string(),
        folder: folder.clone(),
        cancel: Some(cancel),
        ..Default::default()
    };

    // 1. Réception des messages -> état de l'interface, par lots de 50 ms
    spawn(async move {
        while let Some(first) = rx.recv().await {
            let mut batch = vec![first];
            while batch.len() < 200 {
                match rx.try_recv() {
                    Ok(ev) => batch.push(ev),
                    Err(_) => break,
                }
            }
            {
                let mut state = SCAN.write();
                for ev in batch {
                    state.apply(ev);
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });

    // 2. Le travail lui-même
    spawn(async move {
        reporter.info(format!("Ajout du dossier : {folder}"));
        match sqlite::add_folder(&pool, &folder).await {
            Ok(folder_id) => {
                if let Err(e) =
                    library_service::rescan_library(&pool, &folder, &folder_id, reporter.clone()).await
                {
                    reporter.error(format!("❌ Scan interrompu : {e:#}"));
                }
            }
            Err(e) => reporter.error(format!("❌ Erreur ajout dossier : {e:#}")),
        }
        reporter.finished();
        *MEDIA.write() += 1; // rafraîchit la grille (suppose un compteur, comme pour les favoris)
    });
}

#[component]
pub fn ScanModal() -> Element {
    // Hook avant tout retour anticipé : défilement automatique vers la dernière ligne
    use_effect(move || {
        let _ = SCAN.read().lines.len();
        let _ = document::eval(
            "const el = document.getElementById('scan-log'); if (el) { el.scrollTop = el.scrollHeight; }",
        );
    });

    let (open, running, cancelling, cancelled, title, folder, total, done, lines) = {
        let s = SCAN.read();
        (
            s.open,
            s.running,
            s.cancelling,
            s.cancelled,
            s.title.clone(),
            s.folder.clone(),
            s.total,
            s.done,
            s.lines.clone(),
        )
    };

    if !open {
        return rsx! {};
    }

    let pct = if total > 0 { ((done * 100) / total).min(100) } else { 0 };
    let statut = if running {
        "En cours…"
    } else if cancelled {
        "Annulé"
    } else {
        "Terminé"
    };

    rsx! {
        div { class: "scan-backdrop",
            div { class: "scan-modal",
                div { class: "scan-title", "{title}" }
                div { class: "scan-folder", title: "{folder}", "{folder}" }

                div { class: "scan-progress",
                    div { class: "scan-progress-bar", style: "width: {pct}%" }
                }
                div { class: "scan-progress-label",
                    if total > 0 {
                        "{done} / {total} fichiers — {statut}"
                    } else if running {
                        "Recherche des fichiers…"
                    } else {
                        "{statut}"
                    }
                }

                div { id: "scan-log", class: "scan-log",
                    for l in lines.iter() {
                        div { key: "{l.id}", class: "{l.kind.css()}", "{l.text}" }
                    }
                }

                div { class: "scan-actions",
                    if running {
                        button {
                            class: "toolbar-button",
                            disabled: cancelling,
                            onclick: move |_| SCAN.write().request_cancel(),
                            if cancelling { "Annulation…" } else { "Annuler" }
                        }
                    } else {
                        button {
                            class: "toolbar-button scan-primary",
                            onclick: move |_| SCAN.write().open = false,
                            "Fermer"
                        }
                    }
                }
            }
        }
    }
}