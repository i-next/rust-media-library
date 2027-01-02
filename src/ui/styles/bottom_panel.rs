pub const BOTTOM_PANEL_CSS: &str = r#"

    .bottom-panel-row {
        display: flex;
        flex-direction: row;
        height: 100%;      /* hauteur héritée du parent */
        min-height: 0;
        background: var(--bg-panel);
        overflow: hidden;
    }
    .bottom-panel-element{
        padding: 4px;
    }
    .left-bottom-panel {
        flex: 0 0 500px;   /* largeur fixe */
        overflow: hidden;
        display: flex;            /* nouveau */
        align-items: center;      /* centre verticalement */
        justify-content: center;  /* centre horizontalement */
        background: #000;
    }

    .left-bottom-panel img {
        width: 100%;
        height: 100%;
        object-fit: contain;      /* image entière, ratio conservé */
    }

    .center-bottom-panel {
        flex: 1 1 0;       /* prend la place restante */
        min-width: 0;
        overflow-y: auto;
    }

    .right-bottom-panel {
        flex: 0 0 350px;   /* largeur fixe */
        overflow-y: auto;
    }

    .left-bottom-panel,
    .center-bottom-panel,
    .right-bottom-panel {
        min-height: 0;
        box-sizing: border-box; /* padding et bordures inclus */
    }

    .exif-tab { display: flex; flex-direction: column; height: 100%; min-height: 0; }
    .exif-filter { flex: 0 0 auto; margin: 4px; padding: 4px 8px; }
    .exif-table { flex: 1; min-height: 0; overflow-y: auto; }
    .exif-summary-line { margin: 4px 6px; }

    .exif-table summary {
        position: sticky;
        top: 0;
        padding: 2px 6px;
        font-weight: bold;
        cursor: pointer;
        background: var(--bg-panel);
        font-size: var(--font-normal);
    }

    .exif-row {
        display: grid;
        grid-template-columns: 220px 1fr;
        gap: 8px;
        padding: 1px 6px 1px 24px;
        font-size: var(--font-small);
    }
    .exif-name { color: #aaa; }
    .exif-value {
        white-space: pre-wrap;
        word-break: break-all;
        max-height: 6em;   /* Prompt et Workflow défilent dans leur cellule */
        overflow: auto;
    }

    .media-card-meta { display: flex; align-items: center; gap: 6px; }
    .media-card-check { margin: 0; cursor: pointer; accent-color: #4cc2ff; }

    .batch-copy-panel { flex: 1; min-width: 0; padding: 12px; overflow-y: auto; }
    .copy-batch-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        margin-bottom: 10px;
        font-weight: 600;
    }
    .bottom-state-panel{
        height: 35px;
        background: var(--bg-panel);
        font-size: var(--font-normal);
    }
"#;    