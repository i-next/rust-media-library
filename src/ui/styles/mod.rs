pub mod details_panel;
pub mod layout;
pub mod media_grid;
pub mod sidebar;
pub mod toolbar;
pub mod statistics_panel;
pub mod tags_panel;
pub mod media_card;
pub mod panel;
pub mod folders_panel;
pub mod scan_panel;
pub mod theme;
pub mod top_panel;
pub mod bottom_panel;
pub mod meta_data_view;
pub mod ai_analyse_result;
pub mod header_panel;
pub mod bottom_panel_statistic;
pub mod categories_modal;

use std::sync::LazyLock;



pub static APP_CSS: LazyLock<String> =
    LazyLock::new(|| {
        format!(
            "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",
            theme::THEME_CSS,
            layout::LAYOUT_CSS,
            sidebar::SIDEBAR_CSS,
            media_grid::MEDIA_GRID_CSS,
            details_panel::DETAILS_PANEL_CSS,
            toolbar::TOOLBAR_CSS,
            statistics_panel::STATISTICS_PANEL_CSS,
            tags_panel::TAGS_PANEL_CSS,
            media_card::MEDIA_CARD_CSS,
            panel::PANEL_CSS,
            folders_panel::FOLDERS_PANEL_CSS,
            statistics_panel::STATISTICS_PANEL_CSS,
            scan_panel::SCAN_PANEL_CSS,
            top_panel::TOP_PANEL_CSS,
            bottom_panel::BOTTOM_PANEL_CSS,
            meta_data_view::META_DATA_VIEW,
            ai_analyse_result::AI_ANALYSE_RESULT,
            header_panel::HEADER_PANEL,
            bottom_panel_statistic::BOTTOM_PANEL_STATISTIC_CSS,
            categories_modal::CATEGORIES_MODAL_CSS,
        )
    });