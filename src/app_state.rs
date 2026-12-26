use dioxus::prelude::*;
use sqlx::SqlitePool;

use std::collections::HashSet;

use crate::services::scan_progress::ScanState;

pub static SELECTED_CATEGORIES: GlobalSignal<HashSet<i64>> = Signal::global(HashSet::new);
pub static SELECTED_MEDIA: GlobalSignal<Option<i64>> = Signal::global(|| None);

pub static BLACK_AND_WHITE_ONLY: GlobalSignal<bool> = Signal::global(|| false);

pub static FAVORITE: GlobalSignal<bool> = Signal::global(|| false);

pub static SEARCH_TEXT: GlobalSignal<String> = Signal::global(String::new);

pub static SCAN: GlobalSignal<ScanState> = Signal::global(ScanState::default);

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}
