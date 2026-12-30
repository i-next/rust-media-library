use dioxus::prelude::*;
use std::path::PathBuf;
use crate::services::cleaning::{clean_file, CleanParams};

/// Dossier où sont écrits les scans nettoyés
const OUTPUT_DIR: &str = r"D:\IA\Softwares\Photovideomanager\storage\cleanedfiles";
fn scan_params() -> CleanParams {
    CleanParams {
        median_radius: 7,          // poussières plus grosses en pixels à haute résolution
        min_spot_area: 5,          // ignorer le grain
        dark_threshold: Some(45),  // traiter aussi les rayures sombres
        ..CleanParams::default()
    }
}
#[component]
pub fn CleanButton(input: PathBuf) -> Element {
    let mut status = use_signal(String::new);
    let mut running = use_signal(|| false);

    rsx! {
        button {
            class: "folder-button",
            disabled: running(),
            onclick: move |_| {
                let input = input.clone();
                async move {
                    running.set(true);
                    status.set("Nettoyage en cours…".into());

                    let res = tokio::task::spawn_blocking(move || -> Result<u64, String> {
                        let output_dir = PathBuf::from(OUTPUT_DIR);

                        // Sécurité : ne jamais écraser l'original
                        if input.parent() == Some(output_dir.as_path()) {
                            return Err("Le dossier de sortie est celui de l'original".into());
                        }

                        let name = input.file_name().ok_or("Chemin sans nom de fichier")?;
                        let output = output_dir.join(name); // même nom, même extension

                        std::fs::create_dir_all(&output_dir).map_err(|e| e.to_string())?;
                        clean_file(&input, &output, None, &scan_params())
                        .map_err(|e| e.to_string())
                    })
                    .await;

                    match res {
                        Ok(Ok(n)) => status.set(format!("{n} pixels corrigés")),
                        Ok(Err(e)) => status.set(format!("Erreur : {e}")),
                        Err(e) => status.set(format!("Erreur interne : {e}")),
                    }
                    running.set(false);
                }
            },
            if running() { "Nettoyage…" } else { "Nettoyer négatif" }
        }
        p { "{status}" }
    }
}