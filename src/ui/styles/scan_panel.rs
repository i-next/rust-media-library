pub const SCAN_PANEL_CSS: &str = r#"

.scan-panel {

    margin-top: 10px;

    margin-bottom: 20px;

    padding: 10px;

    border: 1px solid var(--border);

    border-radius: 8px;

    background: var(--bg-card);
}

.scan-title {

    font-weight: 600;

    margin-bottom: 6px;
}

.scan-progress {

    color: var(--text-secondary);
}

.progress-bar {

    width: 100%;

    height: 20px;
}

.scan-backdrop {
    position: fixed;
    inset: 0;
    z-index: 2000;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 0, 0, 0.55);
}
.scan-modal {
    width: min(640px, 92vw);
    max-height: 80vh;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: #2b2b2b;
    border: 1px solid #4a4a4a;
    border-radius: 8px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
    color: #e6e6e6;
}
.scan-title { font-weight: 600; font-size: 15px; }
.scan-folder {
    font-size: 12px;
    color: #b5b5b5;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}
.scan-progress {
    height: 10px;
    background: #3a3a3a;
    border-radius: 5px;
    overflow: hidden;
}
.scan-progress-bar {
    height: 100%;
    background: #4cc2ff;
    transition: width 0.1s linear;
}
.scan-progress-label { font-size: 12px; color: #b5b5b5; }
.scan-log {
    flex: 1;
    min-height: 220px;
    max-height: 45vh;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 8px;
    background: #1f1f1f;
    border: 1px solid #3a3a3a;
    border-radius: 4px;
    font-family: Consolas, "Courier New", monospace;
    font-size: 12px;
}
.scan-line { white-space: pre-wrap; overflow-wrap: anywhere; line-height: 1.5; }
.scan-ok { color: #6fcf7f; }
.scan-error { color: #ff8a80; }
.scan-summary {
    margin-top: 6px;
    padding-top: 6px;
    border-top: 1px solid #444;
    color: #4cc2ff;
    font-weight: 600;
}
.scan-actions { display: flex; justify-content: flex-end; }
.scan-actions .toolbar-button { border-color: #4a4a4a; }
.scan-actions .scan-primary { border-color: #4cc2ff; }

"#;