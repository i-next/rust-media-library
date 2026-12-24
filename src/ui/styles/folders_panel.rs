pub const FOLDERS_PANEL_CSS: &str = r#"

.folder-list {

    display: flex;

    flex-direction: column;

    gap: 6px;
}

.folder-item {

    display: flex;

    flex-direction: column;

    gap: 4px;

    padding: 8px;

    background: #232323;

    border: 1px solid #333;

    border-radius: 8px;
}

.folder-header {

    display: flex;

    justify-content: space-between;

    align-items: center;
}

.folder-path {

    color: white;

    font-size: 12px;

    word-break: break-all;
}

.folder-count {

    color: #b0b0b0;

    font-size: 11px;
}

.folder-actions {

    display: flex;

    gap: 6px;
}

.folder-button {

    padding: 4px 8px;

    border: 1px solid #444;

    border-radius: 6px;

    background: #2a2a2a;

    color: white;

    cursor: pointer;
}

.folder-button:hover {

    background: #3a3a3a;
}

.folder-enabled {

    border-left: 4px solid #22c55e;
}

.folder-disabled {

    border-left: 4px solid #ef4444;
}
.folder-button-warning {
    color: #ff9800;
    font-weight: bold;
}

.folder-button-disabled {
    display: none;
}
"#;