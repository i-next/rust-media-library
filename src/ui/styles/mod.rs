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

use std::sync::LazyLock;
/* use toolbar::TOOLBAR_CSS; */
/* use media_card::MEDIA_CARD_CSS; */
/* use folders_panel::FOLDERS_PANEL_CSS;
use statistics_panel::STATISTICS_PANEL_CSS;
use theme::THEME_CSS; */


pub static APP_CSS: LazyLock<String> =
    LazyLock::new(|| {
        format!(
            "{}{}{}{}{}{}{}{}{}{}{}{}{}",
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
        )
    });