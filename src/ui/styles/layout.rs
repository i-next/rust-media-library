pub const LAYOUT_CSS: &str = r#"
:root {
    --sidebar-width: 220px;
    --details-width: 300px;
    --thumb-size: 180px;

    --bg-main: #181818;
    --bg-panel: #202020;
    --bg-card: #2a2a2a;

    --border: #333;
    --border-light: #444;

    --text-main: #f0f0f0;
    --text-secondary: #b0b0b0;

    --accent: #2563eb
}

.app-layout {
    display:flex;
    height:100vh;
    background:var(--bg-main);
    color:var(--text-main);
}

.main-panel {
    flex:1;
    overflow:auto;
    padding:12px;
    background:var(--bg-main);
}

.panel-title {
    padding-left:12px;
    color:#eee;
    margin-top:12px;
}

@media (min-width:3000px) {

    :root {

        --sidebar-width:300px;
        --details-width:420px;
        --thumb-size: 260px;

        --font-size: 16px;
    }
}
"#;