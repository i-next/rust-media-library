use anyhow::{Context, Result};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use std::collections::HashSet;

const CACHE_TTL: Duration = Duration::from_secs(10);
const CHECK_TIMEOUT: Duration = Duration::from_secs(2);

type Cache = Mutex<HashMap<i64, (Instant, bool)>>;

fn cache() -> &'static Cache {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Le dossier existe-t-il et peut-on le lister ? Au bout de 2 s, on le considère inaccessible.
async fn is_accessible(path: String) -> bool {
    let check = tokio::task::spawn_blocking(move || std::fs::read_dir(&path).is_ok());
    matches!(tokio::time::timeout(CHECK_TIMEOUT, check).await, Ok(Ok(true)))
}

/// Identifiants des dossiers activés ET accessibles.
/// `force = true` ignore le cache (utilisé par la surveillance en arrière-plan).
pub async fn accessible_folder_ids(pool: &SqlitePool, force: bool) -> Result<Vec<i64>> {
    let folders: Vec<(i64, String)> = sqlx::query_as("SELECT id, path FROM folders WHERE enabled = 1")
        .fetch_all(pool)
        .await
        .context("accessible_folder_ids : lecture des dossiers")?;

    let mut result = Vec::new();
    let mut to_check = Vec::new();

    {
        let c = cache().lock().unwrap();
        for (id, path) in folders {
            match c.get(&id) {
                Some((t, ok)) if !force && t.elapsed() < CACHE_TTL => {
                    if *ok {
                        result.push(id);
                    }
                }
                _ => to_check.push((id, path)),
            }
        }
    }

    if !to_check.is_empty() {
        // Tous les dossiers à tester en parallèle : un dossier réseau lent ne retarde pas les autres
        let mut set = tokio::task::JoinSet::new();
        for (id, path) in to_check {
            set.spawn(async move { (id, is_accessible(path).await) });
        }
        while let Some(res) = set.join_next().await {
            if let Ok((id, ok)) = res {
                cache().lock().unwrap().insert(id, (Instant::now(), ok));
                if ok {
                    result.push(id);
                }
            }
        }
    }

    result.sort_unstable();
    Ok(result)
}
/// Parmi ces dossiers (id, chemin), lesquels sont accessibles ? Tests en parallèle.
pub async fn accessible_among(folders: Vec<(i64, String)>) -> HashSet<i64> {
    let mut set = tokio::task::JoinSet::new();
    for (id, path) in folders {
        set.spawn(async move { (id, is_accessible(path).await) });
    }
    let mut ok = HashSet::new();
    while let Some(res) = set.join_next().await {
        if let Ok((id, true)) = res {
            ok.insert(id);
        }
    }
    ok
}