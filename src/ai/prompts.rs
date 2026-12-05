pub const IMAGE_ANALYSIS_PROMPT: &str = r#"
Analyse l'image en détail.

Retourne uniquement un JSON valide.

{
  "description": "...",
  "tags": [
    "...",
    "..."
  ],
  "category": "...",
  "black_and_white": true
}

Description :
- français
- une phrase concise

Tags :
- français
- maximum 7 tags
- minuscules
- sans doublons

black_and_white :
- true si l'image est uniquement en noir et blanc ou niveaux de gris
- false si l'image est en couleurs

Ne retourne aucun texte hors JSON.
"#;