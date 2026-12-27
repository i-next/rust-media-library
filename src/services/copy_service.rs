use anyhow::{bail, Context, Result};
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use std::time::Instant;
use crate::services::scan_progress::ScanReporter;

use crate::database::sqlite;

/// Sous-dossiers directs de la racine (nom, chemin complet), triés par nom.
pub async fn list_subfolders(root: &str) -> Result<Vec<(String, String)>> {
    let root = root.to_string();
    tokio::task::spawn_blocking(move || -> Result<Vec<(String, String)>> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(&root).with_context(|| format!("lecture de {root}"))? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.file_type()?.is_dir() && !name.starts_with('.') {
                out.push((name, entry.path().to_string_lossy().to_string()));
            }
        }
        out.sort_by_key(|(n, _)| n.to_lowercase());
        Ok(out)
    })
        .await?
}

/// "photo.jpg" -> "photo (1).jpg", "photo (2).jpg"... jusqu'à trouver un nom libre.
fn unique_destination(dir: &Path, filename: &str) -> PathBuf {
    let candidate = dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let p = Path::new(filename);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(filename);
    let ext = p.extension().and_then(|e| e.to_str());

    let mut i = 1;
    loop {
        let name = match ext {
            Some(e) => format!("{stem} ({i}).{e}"),
            None => format!("{stem} ({i})"),
        };
        let c = dir.join(name);
        if !c.exists() {
            return c;
        }
        i += 1;
    }
}

/// Copie le fichier puis enregistre le lien en base.
/// Renvoie (chemin de la copie, true si un fichier a été copié / false s'il était déjà là).
pub async fn copy_media(
    pool: &SqlitePool,
    media_id: i64,
    src: &str,
    dest_dir: &str,
) -> Result<(PathBuf, bool)> {
    let src = PathBuf::from(src);
    let dest = PathBuf::from(dest_dir);

    let (target, copied) = tokio::task::spawn_blocking(move || -> Result<(PathBuf, bool)> {
        if !src.is_file() {
            bail!("fichier source introuvable : {}", src.display());
        }
        if !dest.is_dir() {
            bail!("dossier de destination introuvable : {}", dest.display());
        }
        let filename = src
            .file_name()
            .context("nom de fichier invalide")?
            .to_string_lossy()
            .to_string();

        // Même nom et même taille déjà présents : on ne recopie pas
        let direct = dest.join(&filename);
        if direct.is_file() && std::fs::metadata(&direct)?.len() == std::fs::metadata(&src)?.len() {
            return Ok((direct, false));
        }

        let target = unique_destination(&dest, &filename);
        std::fs::copy(&src, &target)
            .with_context(|| format!("copie vers {}", target.display()))?;
        Ok((target, true))
    })
        .await??;

    sqlite::record_media_copy(pool, media_id, dest_dir).await?;
    Ok((target, copied))
}

/// Vérifie qu'un nom est un nom de dossier valide (Windows inclus).
fn validate_folder_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("le nom du dossier est vide");
    }
    if name == "." || name == ".." || name.ends_with('.') {
        bail!("nom de dossier invalide (« . », « .. » ou terminé par un point)");
    }
    if name
        .chars()
        .any(|c| c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
    {
        bail!("caractères interdits : < > : \" / \\ | ? *");
    }
    const RESERVES: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
        "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let base = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    if RESERVES.contains(&base.as_str()) {
        bail!("« {name} » est un nom réservé par Windows");
    }
    Ok(())
}

/// Crée un sous-dossier direct de `root` et renvoie son chemin.
pub async fn create_subfolder(root: &str, name: &str) -> Result<PathBuf> {
    let name = name.trim().to_string();
    validate_folder_name(&name)?;
    let root = PathBuf::from(root);

    tokio::task::spawn_blocking(move || -> Result<PathBuf> {
        if !root.is_dir() {
            bail!("dossier de destination introuvable : {}", root.display());
        }
        let target = root.join(&name);
        if target.exists() {
            bail!("« {name} » existe déjà");
        }
        std::fs::create_dir(&target)
            .with_context(|| format!("création de {}", target.display()))?;
        Ok(target)
    })
        .await?
}

pub async fn copy_many(
    pool: &SqlitePool,
    items: Vec<(i64, String)>,
    dest_dir: &str,
    reporter: ScanReporter,
) {
    let started = Instant::now();
    let total = items.len();
    reporter.total(total);
    reporter.info(format!("📂 Destination : {dest_dir}"));
    reporter.info(format!("{total} média(s) à copier"));

    let (mut copies, mut presents, mut erreurs) = (0usize, 0usize, 0usize);
    let mut cancelled = false;

    for (i, (id, src)) in items.iter().enumerate() {
        if reporter.is_cancelled() {
            cancelled = true;
            reporter.info("⏹ Arrêt demandé par l'utilisateur");
            break;
        }

        let nom = Path::new(src)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| src.clone());
        reporter.info(format!("→ {nom}"));

        let t = Instant::now();
        match copy_media(pool, *id, src, dest_dir).await {
            Ok((_, true)) => {
                copies += 1;
                reporter.ok(format!("   ✅ copié en {} ms", t.elapsed().as_millis()));
            }
            Ok((_, false)) => {
                presents += 1;
                reporter.info("   ↷ déjà présent, ignoré");
            }
            Err(e) => {
                erreurs += 1;
                reporter.error(format!("   ❌ {e:#}"));
            }
        }
        reporter.progress(i + 1);
    }

    let etat = if cancelled { "Annulé" } else { "Terminé" };
    reporter.summary(format!(
        "{etat} — {copies} copié(s), {presents} déjà présent(s), {erreurs} erreur(s) sur {total} média(s) en {:.1} s",
        started.elapsed().as_secs_f32()
    ));
}