pub const STATISTICS_PANEL_CSS: &str = r#"

.stats-grid {

    display: grid;

    grid-template-columns: 1fr 1fr;

    gap: 8px;
}

.stats-item {

    background: #232323;

    border: 1px solid #333;

    border-radius: 10px;

    padding: 10px;

    text-align: center;
}

.stats-value {

    font-size: 24px;

    font-weight: 700;

    color: white;
}

.stats-label {

    margin-top: 4px;

    font-size: 12px;

    color: #b0b0b0;
}

@media (min-width:3000px) {

    .stats-value {

        font-size: 32px;
    }

    .stats-label {

        font-size: 15px;
    }
}

"#;