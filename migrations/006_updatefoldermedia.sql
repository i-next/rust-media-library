
-- Colonne + clé étrangère (SQLite n'autorise pas NOT NULL ici, voir plus bas)
ALTER TABLE media
    ADD COLUMN folder_id INTEGER REFERENCES folders(id) ON DELETE CASCADE;

-- Remplissage : on rattache chaque média au dossier le plus spécifique
-- dont le chemin est un préfixe du sien
UPDATE media
SET folder_id = (
    SELECT f.id
    FROM folders f
    WHERE substr(media.path, 1, length(f.path)) = f.path COLLATE NOCASE
      AND (
        substr(f.path, -1) IN ('\', '/')
            OR substr(media.path, length(f.path) + 1, 1) IN ('\', '/')
        )
    ORDER BY length(f.path) DESC
    LIMIT 1
    );

CREATE INDEX IF NOT EXISTS idx_media_folder_id ON media(folder_id);