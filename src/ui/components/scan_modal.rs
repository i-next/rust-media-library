use dioxus::prelude::*;
use sqlx::SqlitePool;
use std::time::Duration;
use std::future::Future;
use crate::app_state::SCAN;
use crate::database::sqlite;
use crate::services::library_service;
use crate::services::scan_progress::{ScanReporter, ScanState};
use crate::watcher::{FOLDERS, MEDIA};
use crate::services::ai_batch_service;

/// Lance un travail avec la popin de progression.
pub fn start_scan<F, Fut>(title: &str, subtitle: String, job: F)
where
    F: FnOnce(ScanReporter) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    if SCAN.peek().running {
        return;
    }
    let (reporter, mut rx, cancel) = ScanReporter::new();

    *SCAN.write() = ScanState {
        open: true,
        running: true,
        title: title.to_string(),
        folder: subtitle,
        cancel: Some(cancel),
        ..Default::default()
    };

    // Réception des messages -> état de l'interface, par lots de 50 ms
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

    // Le travail lui-même
    spawn(async move {
        job(reporter.clone()).await;
        reporter.finished();
        *MEDIA.write() += 1;    // grille de miniatures
        *FOLDERS.write() += 1;  // liste des dossiers : compteurs et bouton 🚀
    });
}

pub fn start_folder_scan(pool: SqlitePool, folder: String) {
    start_scan("Ajout du dossier", folder.clone(), move |reporter| async move {
        reporter.info(format!("Ajout du dossier : {folder}"));
        match sqlite::add_folder(&pool, &folder).await {
            Ok(folder_id) => {
                *FOLDERS.write() += 1;
                if let Err(e) =
                    library_service::rescan_library(&pool, &folder, &folder_id, reporter.clone()).await
                {
                    reporter.error(format!("❌ Scan interrompu : {e:#}"));
                }
            }
            Err(e) => reporter.error(format!("❌ Erreur ajout dossier : {e:#}")),
        }

    });
}

pub fn start_ai_scan(pool: SqlitePool, folder_id: i64, folder_label: String, limit: Option<i64>,) {
    let title = match limit {
        Some(n) => format!("Analyse IA ({n} médias maximum)"),
        None => "Analyse IA".to_string(),
    };
    start_scan(&title, folder_label, move |reporter| async move {
        ai_batch_service::analyze_folder_batch(
            &pool,
            folder_id,
            limit.unwrap_or(i64::MAX),
            reporter,
        )
            .await;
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