PRAGMA foreign_keys = ON;

CREATE TABLE media (
    id INTEGER PRIMARY KEY AUTOINCREMENT,

    path TEXT NOT NULL UNIQUE,

    filename TEXT NOT NULL,

    extension TEXT NOT NULL,

    media_type TEXT NOT NULL,

    thumbnail_path TEXT,

    file_size INTEGER,

    width INTEGER,

    height INTEGER,

    duration REAL,

    favorite INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_media_path
ON media(path);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,

    value TEXT NOT NULL
);

CREATE TABLE ai_analysis (

    id INTEGER PRIMARY KEY AUTOINCREMENT,

    media_id INTEGER NOT NULL,

    model_name TEXT NOT NULL,

    analysis_type TEXT NOT NULL,

    prompt TEXT,

    result_text TEXT NOT NULL,

    raw_json TEXT,

    confidence REAL,

    processing_time_ms INTEGER,

    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY(media_id)
        REFERENCES media(id)
        ON DELETE CASCADE
);

CREATE INDEX idx_ai_media
ON ai_analysis(media_id);

CREATE INDEX idx_ai_type
ON ai_analysis(analysis_type);

CREATE INDEX idx_ai_model
ON ai_analysis(model_name);

CREATE TABLE folders (

    id INTEGER PRIMARY KEY AUTOINCREMENT,

    path TEXT NOT NULL UNIQUE,

    enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE tags (

    id INTEGER PRIMARY KEY AUTOINCREMENT,

    name TEXT NOT NULL UNIQUE
);

CREATE TABLE media_tags (

    media_id INTEGER NOT NULL,

    tag_id INTEGER NOT NULL,

    PRIMARY KEY (
        media_id,
        tag_id
    ),

    FOREIGN KEY (media_id)
        REFERENCES media(id)
        ON DELETE CASCADE,

    FOREIGN KEY (tag_id)
        REFERENCES tags(id)
        ON DELETE CASCADE
);

CREATE INDEX idx_media_tags_media
ON media_tags(media_id);

CREATE INDEX idx_media_tags_tag
ON media_tags(tag_id);

CREATE VIRTUAL TABLE media_search
USING fts5(
    filename,
    tags,
    content='media'
);

CREATE VIRTUAL TABLE media_filename_search
USING fts5(
    filename,
    path,
    extension,
    media_type
);

CREATE TRIGGER media_filename_search_insert
AFTER INSERT ON media
BEGIN
    INSERT INTO media_filename_search(
        rowid,
        filename,
        path
    )
    VALUES(
        NEW.id,
        NEW.filename,
        NEW.path
    );
END;

CREATE TRIGGER media_filename_search_delete
AFTER DELETE ON media
BEGIN
    DELETE FROM media_filename_search
    WHERE rowid = OLD.id;
END;

CREATE TRIGGER media_filename_search_update
AFTER UPDATE ON media
BEGIN
    DELETE FROM media_filename_search
    WHERE rowid = OLD.id;

    INSERT INTO media_filename_search(
        rowid,
        filename,
        path
    )
    VALUES(
        NEW.id,
        NEW.filename,
        NEW.path
    );
END;
