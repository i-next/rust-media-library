pub const THEME_CSS: &str = r#"

:root {

    /* Largeurs */

    --sidebar-width: 220px;
    --details-width: 300px;

    /* Miniatures */

    --thumb-size: 180px;

    /* Couleurs */

    --bg-main: #181818;
    --bg-panel: #202020;
    --bg-card: #2a2a2a;

    --border: #333;
    --border-light: #444;

    --text-main: #f0f0f0;
    --text-secondary: #b0b0b0;

    --accent: #2563eb;

    /* Coins arrondis */

    --radius-small: 8px;
    --radius-medium: 12px;

    /* Ombres */

    --shadow-card:
        0 2px 8px rgba(0,0,0,0.25);

    --shadow-card-hover:
        0 6px 16px rgba(0,0,0,0.35);

    /* Tailles de police */

    --font-small: 12px;
    --font-normal: 13px;
    --font-large: 16px;
}

@media (min-width: 3000px) {

    :root {

        --sidebar-width: 300px;
        --details-width: 420px;

        --thumb-size: 260px;

        --font-small: 14px;
        --font-normal: 16px;
        --font-large: 20px;
    }
}

"#;