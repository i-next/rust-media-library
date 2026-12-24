-- NULL = pas encore analysé (ou information absente), 0 = couleur, 1 = noir et blanc
ALTER TABLE media ADD COLUMN black_and_white INTEGER;

-- Rattrapage depuis l'analyse IA la plus récente de chaque média
UPDATE media
SET black_and_white = (
    SELECT CASE
               WHEN json_valid(ai.raw_json)
                   THEN json_extract(ai.raw_json, '$.black_and_white')
               END
    FROM ai_analysis ai
    WHERE ai.media_id = media.id
    ORDER BY ai.rowid DESC
    LIMIT 1
    )
WHERE EXISTS (
    SELECT 1 FROM ai_analysis ai WHERE ai.media_id = media.id
    );