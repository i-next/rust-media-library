use std::borrow::Cow;
/* use std::fs; */

use dioxus::desktop::Config;

use dioxus::desktop::wry::http::{
    Request as HttpRequest,
    Response as HttpResponse,
};




mod app_state;
mod database;
mod models;
mod services;
mod ui;
mod ai;
mod watcher;

fn main() {

    let rt = tokio::runtime::Runtime::new().unwrap();

    let pool = rt
        .block_on(database::sqlite::init_database())
        .expect("Impossible d'initialiser SQLite");

    rt.block_on(async {
        
        let folders = database::sqlite::get_folders(&pool)
            .await
            .unwrap_or_default();
        println!("Folders au démarrage = {:?}", folders);
        if folders.is_empty() {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                database::sqlite::add_folder(&pool, &folder.to_string_lossy())
                    .await
                    .unwrap();

                println!("Dossier initial ajouté : {}", folder.display());
            }
        }
    });

    let app_state = app_state::AppState { pool: pool.clone() };

    services::storage_service
        ::ensure_storage_layout()
        .expect(
            "Impossible d'initialiser le stockage"
    );
    println!("CONFIG THUMB INSTALLE");

    dioxus::LaunchBuilder::desktop()
        .with_cfg(
            Config::new()
                .with_custom_protocol("thumb", |request: HttpRequest<Vec<u8>>| {
                    let raw = request.uri().path().trim_start_matches('/');
                    let path = urlencoding::decode(raw)
                        .map(|p| p.into_owned())
                        .unwrap_or_default();

                    match std::fs::read(&path) {
                        Ok(bytes) => {
                            let mime = if path.ends_with(".webp") {
                                "image/webp"
                            } else if path.ends_with(".png") {
                                "image/png"
                            } else {
                                "image/jpeg"
                            };

                            HttpResponse::builder()
                                .status(200)
                                .header("Content-Type", mime)
                                .header("Cache-Control", "max-age=31536000, immutable")
                                .body(Cow::Owned(bytes))
                                .unwrap()
                        }
                        Err(error) => {
                            eprintln!("Thumbnail error: {error}");
                            HttpResponse::builder()
                                .status(404)
                                .body(Cow::Owned(Vec::new()))
                                .unwrap()
                        }
                    }
                })
                .with_custom_protocol("media", |request: HttpRequest<Vec<u8>>| {
                    match services::media_protocol::read_media_for_viewer(request.uri().path()) {
                        Some((bytes, mime)) => HttpResponse::builder()
                            .status(200)
                            .header("Content-Type", mime)
                            .header("Cache-Control", "no-cache")
                            .body(Cow::Owned(bytes))
                            .unwrap(),
                        None => {
                            eprintln!("media introuvable : {}", request.uri().path());
                            HttpResponse::builder()
                                .status(404)
                                .body(Cow::Owned(Vec::new()))
                                .unwrap()
                        }
                    }
                }),
        )
        .with_context(app_state)
        .launch(ui::app::App);
}



