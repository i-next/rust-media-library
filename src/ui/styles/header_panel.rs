pub const HEADER_PANEL: &str = r#"
.toolbar-switch {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    user-select: none;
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
    background: #888;
    border-radius: 18px;
    transition: background 0.15s;
}

.switch-slider::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    background: #fff;
    border-radius: 50%;
    transition: transform 0.15s;
}

.toolbar-switch input:checked + .switch-slider {
    background: #4a90d9;
}

.toolbar-switch input:checked + .switch-slider::after {
    transform: translateX(16px);
}

.lm-status { flex: 0 0 auto; }
.lm-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 280px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0 8px;
    height: 28px;
    border-radius: 4px;
}
.lm-ok { color: #6fcf7f; }
.lm-off { color: #ff8a80; }
.lm-busy { color: #ffd166; }
.lm-select { max-width: 280px; }
"#;