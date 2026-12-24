use dioxus::prelude::*;
use sqlx::SqlitePool;

use std::collections::HashSet;

pub static SELECTED_CATEGORIES: GlobalSignal<HashSet<i64>> = Signal::global(HashSet::new);
pub static SELECTED_MEDIA: GlobalSignal<Option<i64>> = Signal::global(|| None);

pub static BLACK_AND_WHITE_ONLY: GlobalSignal<bool> = Signal::global(|| false);

pub static FAVORITE: GlobalSignal<bool> = Signal::global(|| false);

pub static SEARCH_TEXT: GlobalSignal<String> = Signal::global(String::new);
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}

/* pub static DB_VERSION: GlobalSignal<u64> = Signal::global(|| 0);

pub fn notify_db_changed() {
    *DB_VERSION.write() += 1;
    println!({DB_VERSION});
} */