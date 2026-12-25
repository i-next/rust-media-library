pub const MEDIA_CARD_CSS: &str = r#"

.media-card {

    position: relative;

    overflow: hidden;

    background: var(--bg-card);

    border: 1px solid var(--border);

    border-radius: var(--radius-medium);

    cursor: pointer;

    transition: all 0.2s ease;
}
    .media-card-status {

    position: absolute;

    top: 8px;

    left: 8px;

    display: flex;

    gap: 6px;

    z-index: 20;
}

/* Badges en haut à gauche : alignés côte à côte */
.media-card-badges {
    position: absolute;
    top: 8px;
    left: 8px;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 2px;
}

.media-card-badge {
    padding: 4px;
    font-size: 16px;
    line-height: 1;
    background: none;
    color: white;
}

/* Favori : même taille, même hauteur de ligne, donc même alignement vertical */
.media-card-favorite {
    position: absolute;
    top: 8px;
    right: 8px;
    z-index: 20;
    padding: 4px;
    font-size: 16px;
    line-height: 1;
    background: none;
}


.media-grid {

    display: grid;

    gap: 16px;

    grid-template-columns:
        repeat(
            auto-fill,
            minmax(var(--thumb-size), 1fr)
        );

    padding: 12px;
}



.media-card:hover {

    border-color: #555;

    transform: translateY(-2px);

    box-shadow: 0 6px 16px rgba(0,0,0,0.35);
}

.media-card-image {
  display: block;
  width: 100%;
  aspect-ratio: 1 / 1;   /* zone d'image carrée, identique pour toutes les cartes */
  object-fit: contain;   /* image entière, proportions conservées */
  background: #1e1e1e; 

/*     width: 100%;

    height: var(--thumb-size);

    object-fit: cover;

    display: block; */

    border-bottom: 1px solid #333;
}

.media-card-image-placeholder {

    height: var(--thumb-size);

    display: flex;

    align-items: center;

    justify-content: center;

    background: #2a2a2a;

    font-size: 48px;

    border-bottom: 1px solid #333;
}

.media-card-body {

    padding: 10px;
}

.media-card-title {

    color: #f0f0f0;

    font-size: 13px;

    font-weight: 500;

    overflow: hidden;

    text-overflow: ellipsis;

    white-space: nowrap;
}
.media-card-thumbnail {

    position: relative;
}
.media-card-extension {

    margin-top: 6px;

    color: #999;

    font-size: 11px;
}


.media-card-selected {

    border: 2px solid var(--accent);

    box-shadow:
        0 0 0 1px var(--accent),
        0 4px 12px rgba(0,0,0,0.35);
}

@media (min-width: 3000px) {

    .media-card-image {

        width: 100%;

        height: var(--thumb-size);

        object-fit: cover;
    }

    .media-card-image-placeholder {

        height: var(--thumb-size);
    }

    .media-card-title {

        font-size: 16px;
    }

    .media-card-extension {

        font-size: 14px;
    }
}

"#;