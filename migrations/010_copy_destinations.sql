CREATE TABLE IF NOT EXISTS copy_destinations (
    id   INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS media_copies (
    media_id       INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
    destination_id INTEGER NOT NULL REFERENCES copy_destinations(id) ON DELETE CASCADE,
    copied_at      TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (media_id, destination_id)
);

CREATE INDEX IF NOT EXISTS idx_media_copies_destination
    ON media_copies(destination_id);