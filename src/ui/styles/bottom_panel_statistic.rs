pub const BOTTOM_PANEL_STATISTIC_CSS: &str = r#"
.panel-statistic {
    --tb-bg: #2b2b2b;
    --tb-border: #1c1c1c;
    --tb-text: #e6e6e6;
    --tb-muted: #b5b5b5;
    --tb-hover: #3a3a3a;
    --tb-pressed: #454545;
    --tb-field: #333333;
    --tb-field-border: #4a4a4a;
    --tb-separator: #4a4a4a;
    --tb-accent: #4cc2ff;

    display: flex;
    align-items: center;
    gap: 4px;
    min-height: 25px;
    padding: 4px 8px;

    flex-wrap: nowrap;
    overflow: hidden;
    white-space: nowrap;

    background: var(--tb-bg);
    border-bottom: 1px solid var(--tb-border);
    color: var(--tb-text);
    font-family: "Segoe UI", system-ui, sans-serif;
    font-size: 11px;
    user-select: none;
}


.panel-statistic-separator {
    flex: 0 0 auto;
    width: 1px;
    align-self: stretch;
    margin: 6px 8px;
    background: var(--tb-separator);
}

"#;