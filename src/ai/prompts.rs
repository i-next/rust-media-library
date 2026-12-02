pub const IMAGE_ANALYSIS_PROMPT: &str = r#"
Analyse cette image en détail.

Retourne uniquement un JSON en français:

{
  "description": "...",
  "tags": [
    "...",
    "..."
  ],
  "category": "...",
}

Pas de markdown.
Pas d'explication.
JSON uniquement.
"#;