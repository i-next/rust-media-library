pub const TOOLBAR_CSS: &str = r#"
/* ---------- Barre d'outils ---------- */
.toolbar {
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
    min-height: 40px;
    padding: 4px 8px;

    flex-wrap: nowrap;
    overflow: hidden;
    white-space: nowrap;

    background: var(--tb-bg);
    border-bottom: 1px solid var(--tb-border);
    color: var(--tb-text);
    font-family: "Segoe UI", system-ui, sans-serif;
    font-size: 13px;
    user-select: none;
}

.toolbar-group {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: 0 0 auto;
}

.toolbar-separator {
    flex: 0 0 auto;
    width: 1px;
    align-self: stretch;
    margin: 6px 8px;
    background: var(--tb-separator);
}

.toolbar-spacer {
    flex: 1 1 0;
    min-width: 0;
}

.toolbar-label {
    flex: 0 0 auto;
    padding: 0 2px 0 6px;
    color: var(--tb-muted);
}

/* ---------- Boutons plats : cadre visible seulement au survol ---------- */
.toolbar-button {
    flex: 0 0 auto;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: 4px;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
}

.toolbar-button:hover {
    background: var(--tb-hover);
    border-color: var(--tb-field-border);
}

.toolbar-button:active {
    background: var(--tb-pressed);
}

/* ---------- Listes déroulantes ---------- */
.toolbar-select {
    flex: 0 0 auto;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--tb-field-border);
    border-radius: 4px;
    background: var(--tb-field);
    color: inherit;
    font: inherit;
}

.toolbar-select:hover {
    background: var(--tb-hover);
}

/* ---------- Recherche : seul élément qui rétrécit ---------- */
.toolbar-search {
    flex: 0 1 220px;
    min-width: 100px;
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--tb-field-border);
    border-bottom-color: #8a8a8a;
    border-radius: 4px;
    background: var(--tb-field);
    color: inherit;
    font: inherit;
}

.toolbar-search:focus {
    outline: none;
    border-bottom: 2px solid var(--tb-accent);
}

/* ---------- Interrupteurs ---------- */
.toolbar-switch {
    flex: 0 0 auto;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 8px;
    border-radius: 4px;
    cursor: pointer;
}

.toolbar-switch:hover {
    background: var(--tb-hover);
}

.toolbar-switch input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
}

.switch-slider {
    position: relative;
    width: 34px;
    height: 18px;
    border: 1px solid #8a8a8a;
    border-radius: 18px;
    background: transparent;
    transition: background 0.12s, border-color 0.12s;
}

.switch-slider::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #cfcfcf;
    transition: transform 0.12s, background 0.12s;
}

.toolbar-switch input:checked + .switch-slider {
    background: var(--tb-accent);
    border-color: var(--tb-accent);
}

.toolbar-switch input:checked + .switch-slider::after {
    background: #1b1b1b;
    transform: translateX(16px);
}

/* ---------- Focus clavier ---------- */
.toolbar-button:focus-visible,
.toolbar-select:focus-visible,
.toolbar-switch input:focus-visible + .switch-slider {
    outline: 2px solid var(--tb-accent);
    outline-offset: 1px;
}

/* ---------- Écrans étroits : on masque d'abord les textes ---------- */
@media (max-width: 1100px) {
    .toolbar-label,
    .toolbar-button span:not(.toolbar-icon) {
        display: none;
    }
}

@media (max-width: 800px) {
    .toolbar-search {
        display: none;
    }
}

/* ---------- Très grands écrans ---------- */
@media (min-width: 3000px) {
    .toolbar {
        font-size: 16px;
        min-height: 48px;
        padding: 6px 12px;
    }

    .toolbar-button,
    .toolbar-select,
    .toolbar-search,
    .toolbar-switch {
        height: 34px;
    }
}

/* ---------- Règles historiques conservées (utilisées ailleurs) ---------- */
.toolbar-row {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
}

.toolbar-checkbox {
    display: flex;
    align-items: center;
    gap: 6px;
}

.toolbar-actions {
    display: flex;
    gap: 10px;
    margin-bottom: 16px;
}

.toolbar-categories {
    min-width: 220px;
}

.category-filter {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 8px;
}
"#;