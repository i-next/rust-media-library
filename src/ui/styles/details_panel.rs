pub const DETAILS_PANEL_CSS: &str = r#"

.details-panel {

    width: var(--details-width);
    min-width: var(--details-width);

    background: #202020;

    border-left: 1px solid #333;

    overflow: auto;

    padding: 16px;
}

.details-title {

    font-size: 18px;
    font-weight: 600;

    margin-bottom: 12px;
}

.details-preview {

    width: 100%;

    border-radius: 10px;

    border: 1px solid #333;

    margin-bottom: 16px;
}

.details-section {

    margin-top: 16px;
    margin-bottom: 16px;
}

.details-tags {

    display: flex;

    flex-wrap: wrap;

    gap: 6px;
}

.tag-badge {

    background: #2f2f2f;

    color: white;

    border: 1px solid #444;

    border-radius: 14px;

    padding: 4px 10px;

    font-size: 12px;
}
.details-meta {
    color: #888;
    font-size: 13px;
}

.details-section {
    margin-top: 16px;
    margin-bottom: 16px;
}

.details-subtitle {
    color: white;
    font-weight: 600;
    margin-bottom: 8px;
}

.details-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
}

.details-button {
    padding: 8px 12px;
    border-radius: 8px;
    border: 1px solid #444;
    background: #2a2a2a;
    color: white;
    cursor: pointer;
}

.details-button:hover {
    background: #353535;
}

.details-button {

    width: 100%;

    margin-bottom: 10px;

    padding: 8px;

    border: 1px solid var(--border-light);

    border-radius: 8px;

    background: var(--bg-card);

    color: var(--text-main);

    cursor: pointer;
}

.details-button:hover {

    background: #353535;
}

.details-path {

    word-break: break-all;

    font-size: 12px;

    color: var(--text-secondary);
}

.details-tags-container {

    display: flex;

    flex-wrap: wrap;

    gap: 6px;

    margin-bottom: 12px;
}
.ai-result {

    margin-top: 12px;

    padding: 10px;

    background: var(--bg-card);

    border: 1px solid var(--border);

    border-radius: var(--radius-small);
}

.ai-error {

    margin-top: 10px;

    color: #ff6b6b;
}
.ai-result {

    margin-top: 12px;

    padding: 10px;

    background: var(--bg-card);

    border: 1px solid var(--border);

    border-radius: var(--radius-small);
}

.ai-error {

    color: #ff6b6b;

    margin-top: 10px;
}
.ai-result {

    margin-top: 12px;

    padding: 10px;

    background: var(--bg-card);

    border: 1px solid var(--border);

    border-radius: 8px;
}
"#;