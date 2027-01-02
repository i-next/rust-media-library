use dioxus::prelude::*;
use sqlx::SqlitePool;
use crate::models::media::MediaFile;
use crate::database::sqlite;
use crate::watcher::MEDIA;
use crate::app_state::AppState;

#[component]
pub fn ChangeFavoriteButton(
    media: ReadOnlySignal<MediaFile>    
) -> Element {
    let mut favori = use_signal(|| media().favorite);
    use_effect(move || favori.set(media().favorite));
    let pool_fav = use_context::<AppState>().pool;
    rsx!{
        button {
            class: "folder-button",
            onclick: move |_| {
                let pool = pool_fav.clone();
                let id = media().id;
                let nouveau = !favori();
                favori.set(nouveau); // affichage immédiat

                spawn(async move {
                    match sqlite::set_favorite(&pool, id, nouveau).await {
                        Ok(()) => {
                            *MEDIA.write() += 1; // rafraîchit grille et panneau de détail
                        }
                        Err(e) => {
                            eprintln!("favori : {e:#}");
                            favori.set(!nouveau); // annule l'affichage en cas d'échec
                        }
                    }
                });
            },
            if favori() {
                "☆ Retirer des favoris"
            } else {
                "⭐ Ajouter aux favoris"
            }
        }
    }
}