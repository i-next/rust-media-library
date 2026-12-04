pub const MEDIA_GRID_CSS: &str = r#"

.media-grid {


    display: grid;

    gap: 16px;

    grid-template-columns:
        repeat(
            auto-fill,
            minmax(var(--thumb-size), 1fr)
        );
}

.media-list {

    display: flex;

    flex-direction: column;

    gap: 8px;
}

.media-list .media-card {

    display: flex;

    align-items: center;
}

.media-list .media-card-image {

    width: 120px;

    height: 70px;

    flex-shrink: 0;
}


"#;