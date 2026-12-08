pub const TOOLBAR_CSS: &str = r#"
.toolbar {
    display: flex;
    flex-direction: column;

    gap: 10px;

    padding: 12px;

    background: #202020;

    border-bottom: 1px solid #333;
}

.toolbar-row {
    display: flex;

    align-items: center;

    gap: 12px;

    flex-wrap: wrap;
}

.toolbar-search {
    width: 100%;

    padding: 8px 12px;

    border-radius: 8px;

    border: 1px solid #444;

    background: #2a2a2a;

    color: white;
}

.toolbar-select {
    padding: 6px 10px;

    border-radius: 6px;

    border: 1px solid #444;

    background: #2a2a2a;

    color: white;
}

.toolbar-checkbox {
    display: flex;

    align-items: center;

    gap: 6px;
}

.toolbar-button {
    padding: 8px 12px;

    border: 1px solid #444;

    border-radius: 8px;

    background: #2a2a2a;

    color: white;

    cursor: pointer;
}

.toolbar-button:hover {
    background: #3a3a3a;
}

.toolbar-actions {

    display: flex;

    gap: 10px;

    margin-bottom: 16px;
}

.toolbar-button {

    padding: 6px 10px;

    font-size: 13px;

    cursor: pointer;

    border: 1px solid var(--border-light);

    border-radius: 8px;

    background: var(--bg-card);

    color: var(--text-main);
}

.toolbar-button:hover {

    background: #353535;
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

@media (min-width: 3000px) {

    .toolbar {
        padding: 18px;
    }

    .toolbar-search {
        font-size: 16px;
    }

    .toolbar-select {
        font-size: 16px;
    }

    .toolbar-button {
        font-size: 16px;
    }
}
"#;