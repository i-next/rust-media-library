CREATE VIRTUAL TABLE IF NOT EXISTS media_fts USING fts5(
    filename, description, tags,
    tokenize = 'unicode61 remove_diacritics 2'
);

DELETE FROM media_fts;

INSERT INTO media_fts(rowid, filename, description, tags)
SELECT
    m.id,
    m.filename,
    COALESCE((
        SELECT CASE WHEN json_valid(ai.raw_json)
                    THEN json_extract(ai.raw_json, '$.description') END
        FROM ai_analysis ai
        WHERE ai.media_id = m.id
        ORDER BY ai.rowid DESC LIMIT 1
    ), ''),
    COALESCE((
        SELECT group_concat(je.value, ' ')
        FROM json_each((
            SELECT ai.raw_json
            FROM ai_analysis ai
            WHERE ai.media_id = m.id AND json_valid(ai.raw_json)
            ORDER BY ai.rowid DESC LIMIT 1
        ), '$.tags') je
    ), '')
FROM media m;