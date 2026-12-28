use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct LmModel {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LmStatus {
    /// Connexion refusée ou délai dépassé
    Offline,
    /// Serveur joignable : modèles installés et modèles chargés
    Online { available: Vec<LmModel>, loaded: Vec<LmModel> },
    Error(String),
}

#[derive(Deserialize)]
struct ModelsResponse {
    models: Vec<RawModel>,
}

#[derive(Deserialize)]
struct RawModel {
    #[serde(rename = "type")]
    kind: String,
    key: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    loaded_instances: Vec<serde_json::Value>,
}

impl RawModel {
    fn to_model(&self) -> LmModel {
        LmModel {
            key: self.key.clone(),
            name: self.display_name.clone().unwrap_or_else(|| self.key.clone()),
        }
    }
}

pub async fn fetch_status(base_url: &str) -> LmStatus {
    let client = match reqwest::Client::builder().timeout(Duration::from_secs(2)).build() {
        Ok(c) => c,
        Err(e) => return LmStatus::Error(e.to_string()),
    };
    let url = format!("{}/api/v1/models", base_url.trim_end_matches('/'));

    let resp = match client.get(&url).send().await {
        Ok(r) => r,
        Err(e) if e.is_connect() || e.is_timeout() => return LmStatus::Offline,
        Err(e) => return LmStatus::Error(e.to_string()),
    };

    match resp.status().as_u16() {
        200 => {}
        401 | 403 => return LmStatus::Error("jeton d'API requis par LM Studio".into()),
        404 => return LmStatus::Error("API v1 introuvable : LM Studio 0.4.0 ou plus requis".into()),
        code => return LmStatus::Error(format!("réponse HTTP {code}")),
    }

    let body: ModelsResponse = match resp.json().await {
        Ok(b) => b,
        Err(e) => return LmStatus::Error(format!("réponse illisible : {e}")),
    };

    // Seuls les modèles de langage nous intéressent (pas les embeddings)
    let llms: Vec<&RawModel> = body.models.iter().filter(|m| m.kind == "llm").collect();
    let available = llms.iter().map(|m| m.to_model()).collect();
    let loaded = llms
        .iter()
        .filter(|m| !m.loaded_instances.is_empty())
        .map(|m| m.to_model())
        .collect();

    LmStatus::Online { available, loaded }
}

/// Charge un modèle. L'appel revient quand le chargement est terminé.
pub async fn load_model(base_url: &str, key: &str) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .build()?;
    let url = format!("{}/api/v1/models/load", base_url.trim_end_matches('/'));

    let resp = client
        .post(&url)
        .json(&serde_json::json!({ "model": key }))
        .send()
        .await
        .context("connexion à LM Studio")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        bail!("chargement refusé ({status}) : {body}");
    }
    Ok(())
}