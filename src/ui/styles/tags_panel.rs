pub const TAGS_PANEL_CSS: &str = r#"

.tags-search {

    width: 100%;

    padding: 8px;

    margin-bottom: 10px;

    border-radius: 8px;

    border: 1px solid #444;

    background: #1f1f1f;

    color: white;

    box-sizing: border-box;
}

.tag-list {

    display: flex;

    flex-direction: column;

    gap: 6px;

    max-height: 400px;

    overflow-y: auto;
}

.tag-item {

    display: flex;

    justify-content: space-between;

    align-items: center;

    padding: 6px 8px;

    border-radius: 8px;

    background: #232323;

    cursor: pointer;

    transition: background 0.15s;
}

.tag-item:hover {

    background: #303030;
}

.tag-item-selected {

    background: #2563eb;
}

.tag-name {

    color: white;

    overflow: hidden;

    text-overflow: ellipsis;

    white-space: nowrap;
}

.tag-count {

    color: #bbbbbb;

    font-size: 12px;
}

.tag-clear-button {

    width: 100%;

    margin-top: 10px;

    padding: 8px;

    border: 1px solid #444;

    border-radius: 8px;

    background: #2a2a2a;

    color: white;

    cursor: pointer;
}

.tag-clear-button:hover {

    background: #353535;
}

"#;