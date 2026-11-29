pub const LAYOUT_CSS: &str = r#"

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