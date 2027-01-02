use dioxus::prelude::*;
use sqlx::SqlitePool;

use std::collections::HashSet;
use std::collections::BTreeMap;

use crate::models::media::MediaFile;
use crate::services::scan_progress::ScanState;
use crate::services::lmstudio_service::LmStatus;

pub static SELECTED_CATEGORIES: GlobalSignal<HashSet<i64>> = Signal::global(HashSet::new);
pub static SELECTED_MEDIA: GlobalSignal<Option<i64>> = Signal::global(|| None);

pub static BLACK_AND_WHITE_ONLY: GlobalSignal<bool> = Signal::global(|| false);

pub static FAVORITE: GlobalSignal<bool> = Signal::global(|| false);

pub static VIDEO_FILTER: GlobalSignal<bool> = Signal::global(|| false);

pub static SEARCH_TEXT: GlobalSignal<String> = Signal::global(String::new);

pub static SCAN: GlobalSignal<ScanState> = Signal::global(ScanState::default);

/// Dossier racine de copie (réglage `copy_destination_root`), None s'il n'est pas défini
pub static COPY_ROOT: GlobalSignal<Option<String>> = Signal::global(|| None);

/// Médias cochés dans la grille, indexés par id (le MediaFile évite une relecture en base)
pub static CHECKED_MEDIA: GlobalSignal<BTreeMap<i64, MediaFile>> = Signal::global(BTreeMap::new);


/// None = première vérification en cours
pub static LM_STATUS: GlobalSignal<Option<LmStatus>> = Signal::global(|| None);

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}
