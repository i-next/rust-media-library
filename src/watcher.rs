use dioxus::prelude::*;
use sqlx::SqlitePool;
use std::time::Duration;

pub static FOLDERS: GlobalSignal<i64> = Signal::global(|| 0);
pub static MEDIA: GlobalSignal<i64> = Signal::global(|| 0);
pub static SETTINGS: GlobalSignal<i64> = Signal::global(|| 0);

pub static AI_ANALYSIS: GlobalSignal<i64> = Signal::global(|| 0);
// Pour surveiller une table de plus : un signal et une ligne ici
static TABLES: [(&str, &GlobalSignal<i64>); 4] = [("folders", &FOLDERS), ("media", &MEDIA), ("settings", &SETTINGS), ("ai_analysis", &AI_ANALYSIS)];

async fn installer(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS table_versions (
             nom TEXT PRIMARY KEY,
             version INTEGER NOT NULL DEFAULT 0
         )",
    )
    .execute(pool)
    .await?;

    for (table, _) in TABLES {
        sqlx::query("INSERT OR IGNORE INTO table_versions (nom) VALUES (?)")
            .bind(table)
            .execute(pool)
            .await?;

        for op in ["INSERT", "UPDATE", "DELETE"] {
            let sql = format!(
                "CREATE TRIGGER IF NOT EXISTS {table}_{op}_version AFTER {op} ON {table}
                 BEGIN
                     UPDATE table_versions SET version = version + 1 WHERE nom = '{table}';
                 END"
            );
            sqlx::query(&sql).execute(pool).await?;
        }
    }
    Ok(())
}

pub fn use_surveillance(pool: SqlitePool) {
    use_future(move || {
        let pool = pool.clone();
        async move {
            if let Err(e) = installer(&pool).await {
                eprintln!("installation : {e}");
                return;
            }
            loop {
                let lignes = sqlx::query_as::<_, (String, i64)>(
                    "SELECT nom, version FROM table_versions",
                )
                .fetch_all(&pool)
                .await;

                for (nom, version) in lignes.unwrap_or_default() {
                    if let Some((_, signal)) = TABLES.iter().find(|(t, _)| *t == nom) {
                        if *signal.peek() != version {
                            *signal.write() = version;
                        }
                    }
                }
                tokio::time::sleep(Duration::from_millis(2000)).await;
            }
        }
    });
}