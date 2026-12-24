use dioxus::prelude::*;

use crate::services::library_service;
use crate::{app_state::AppState, database::sqlite};
use crate::ai::models::VisionAnalysis;
use crate::ai::analysis_service::AnalysisService;
use crate::ui::styles::APP_CSS;
use crate::ui::components::top_panel::TopPanel;
/* use crate::ui::components::statistics_panel::StatisticsPanel;
use crate::ui::components::folders_panel::{
    FolderViewModel,
    FoldersPanel,
};
use crate::ui::components::toolbar::Toolbar;
use crate::ui::components::tags_panel::{
    TagViewModel,
    TagsPanel,
};
use crate::ui::components::media_grid::MediaGrid;
use crate::ui::components::details_panel::DetailsPanel;
use crate::database::ai_repository;
use crate::ui::components::toolbar::CategoryViewModel; */
#[component]
pub fn App() -> Element {
     
    /* let state = use_context::<AppState>();
    let search_text = use_signal(String::new);
    use crate::models::media::MediaFile;

    let selected_media = use_signal(|| None::<MediaFile>);
    let pool = state.pool.clone();


    let scan_progress = use_signal(|| (0usize, 0usize));
    let refresh_counter = use_signal(|| 0u64);

    let is_scanning = use_signal(|| false);
    let pool_for_medias = pool.clone();
    let pool_for_folders = pool.clone();
    let pool_for_rescan = pool.clone();
    let pool_for_tag_search = pool.clone();
    let medias = use_resource(move || {
        let pool = pool_for_medias.clone();

        let search = search_text();

        let _refresh = refresh_counter();

        async move {
            if search.trim().is_empty() {
                sqlite::get_visible_media(&pool).await.unwrap_or_default()
            } else {
                sqlite::search_media(&pool, &search)
                    .await
                    .unwrap_or_default()
            }
        }
    });

    let mut show_favorites =
    use_signal(|| false);
    let mut sort_mode =
        use_signal(|| "default".to_string());

    let selected_tag =
        use_signal(|| None::<String>);

    let folders = use_resource(move || {
        let pool = pool_for_folders.clone();

        let _refresh = refresh_counter();

        async move { sqlite::get_folders(&pool).await.unwrap_or_default() }
    });
    let tag_matches = use_resource(move || {

        let pool =
            pool_for_tag_search.clone();

        let selected =
            selected_tag();

        async move {

            match selected {

                Some(tag) => {

                    sqlite::search_media_paths_by_tag(
                        &pool,
                        &tag,
                    )
                    .await
                    .unwrap_or_default()
                }

                None => Vec::<String>::new(),
            }
        }
    });
    let tagged_paths =
        tag_matches
            .read_unchecked()
            .as_ref()
            .cloned()
            .unwrap_or_default();



    let medias_sorted = if let Some(list) = &*medias.read_unchecked() {
        
        let mut medias = list.clone();

        match sort_mode().as_str() {
            "default" => {
                medias.sort_by(|a, b| {
                    a.id.cmp(&b.id)
                });
            }

            "name" => {
                medias.sort_by(|a, b| {
                    a.filename.cmp(&b.filename)
                });
            }

            "favorite" => {
                medias.sort_by_key(|m| !m.favorite);
            }

            "size" => {
                medias.sort_by_key(
                    |m| std::cmp::Reverse(
                        m.file_size.unwrap_or(0)
                    )
                );
            }

            "duration" => {
                medias.sort_by(|a, b| {
                    b.duration
                        .partial_cmp(&a.duration)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            }

            "extension" => {
                medias.sort_by(|a, b| {
                    a.extension.cmp(&b.extension)
                });
            }

            _ => {
                medias.sort_by(|a, b| {
                    a.id.cmp(&b.id)
                });
            }
        }

        medias

    } else {
        Vec::new()
    };
    let selected_categories =
            use_signal(Vec::<String>::new);
    let medias_filtered =
        medias_sorted
            .clone()
            .into_iter()
            .filter(|media| {

                let categories =
                    selected_categories();

                if categories.is_empty() {
                    return true;
                }

                media.category_name
                    .as_ref()
                    .map(|category| {

                        categories.contains(
                            category
                        )

                    })
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>();
    let pool_for_tag_panel =
        pool.clone();

    let tags_panel = use_resource(move || {

        let pool =
            pool_for_tag_panel.clone();

        let _refresh =
            refresh_counter();

        async move {

            sqlite::get_tag_counts(&pool)
                .await
                .unwrap_or_default()
        }
    });
    let pool_for_stats =
        pool.clone();

    let stats = use_resource(move || {

        let pool =
            pool_for_stats.clone();

        let _refresh =
            refresh_counter();

        async move {

            sqlite::get_library_stats(&pool)
                .await
                .ok()
        }
    });


    let current_analysis =
        use_signal(|| None::<VisionAnalysis>);

    let toggle_folder = Callback::new({

        let pool =
            pool_for_rescan.clone();

        let mut refresh =
            refresh_counter;

        move |(path, checked): (String, bool)| {

            let pool =
                pool.clone();

            spawn(async move {

                let _ =
                    sqlite::set_folder_enabled(
                        &pool,
                        &path,
                        checked,
                    )
                    .await;

                let current =
                    refresh();

                refresh.set(
                    current + 1
                );
            });
        }
    });
    let delete_folder = Callback::new({

        let pool =
            pool_for_rescan.clone();

        let mut refresh =
            refresh_counter;

        move |path: String| {

            let pool =
                pool.clone();

            spawn(async move {

                println!(
                    "Deleting folder {}",
                    path
                );

                match sqlite::remove_folder(
                    &pool,
                    &path,
                )
                .await {

                    Ok(_) => {

                        println!(
                            "Folder deleted"
                        );

                        let current =
                            refresh();

                        refresh.set(
                            current + 1
                        );
                    }

                    Err(e) => {

                        eprintln!(
                            "Delete error: {}",
                            e
                        );
                    }
                }
            });
        }
    });

    let categories_resource =
        use_resource({

            let pool = pool.clone();
            let _refresh = refresh_counter();

            move || {

                let pool =
                    pool.clone();

                async move {

                    sqlite::get_category_counts(
                        &pool
                    )
                    .await
                    .unwrap_or_default()
                }
            }
        });

    let select_media =
        Callback::new({

            let mut selected_media =
                selected_media;

            let current_analysis =
                current_analysis;
            
            let pool =
                pool.clone();

            move |media: MediaFile| {

                selected_media.set(
                    Some(media.clone())
                );

                let pool =
                    pool.clone();
                let mut analysis_signal =
                    current_analysis;
                spawn(async move {

                    match ai_repository::get_analysis_json(
                        &pool,
                        media.id,
                    )
                    .await
                    {
                        
                        Ok(result) => {
                            
                            analysis_signal.set(
                                result
                            );
                            println!("Analyse injectée dans le signal");
                        }

                        Err(error) => {

                            eprintln!(
                                "Erreur analyse IA : {}",
                                error
                            );

                            analysis_signal.set(
                                None
                            );
                        }
                    }
                });
            }
        });

    let select_tag =
        Callback::new({

            let mut selected_tag =
                selected_tag;

            move |tag_name: String| {

                selected_tag.set(
                    Some(tag_name)
                );
            }
        });

    let clear_tag_filter =
        Callback::new({

            let mut selected_tag =
                selected_tag;

            move |_: ()| {

                selected_tag.set(None);
            }
        });

    

    let pool_for_media_tags =
        pool.clone();

    let media_tags = use_resource(move || {

        let pool =
            pool_for_media_tags.clone();

        let selected = selected_media();

        let refresh = refresh_counter();

        async move {

            let _ = refresh;

            match selected {

                Some(media) => {

                    sqlite::get_media_tags(
                        &pool,
                        &media.path,
                    )
                    .await
                    .unwrap_or_default()
                }

                None => vec![],
            }
        }
    });

    let toggle_favorite =
    Callback::new({

        let pool =
            state.pool.clone();

        let mut refresh =
            refresh_counter;

        let mut selected_media_signal =
            selected_media;

        move |path: String| {

            let pool =
                pool.clone();

            spawn(async move {

                let current_media =
                    selected_media_signal();

                if let Some(media) =
                    current_media.clone()
                {
                    let new_value =
                        !media.favorite;

                    let _ =
                        sqlite::set_favorite(
                            &pool,
                            &path,
                            new_value,
                        )
                        .await;

                    let mut updated =
                        media.clone();

                    updated.favorite =
                        new_value;

                    selected_media_signal
                        .set(Some(updated));

                    let current =
                        refresh();

                    refresh.set(
                        current + 1
                    );
                }
            });
        }
    });
    let current_tags: Vec<String> =
        media_tags
            .read_unchecked()
            .as_ref()
            .map(|tags| {
                tags.iter()
                    .map(|tag| tag.name.clone())
                    .collect()
            })
            .unwrap_or_default();

    let pool_for_all_tags =
        pool.clone();

    let all_tags = use_resource(move || {

        let pool =
            pool_for_all_tags.clone();

        let _refresh =
            refresh_counter();

        async move {

            sqlite::get_tags(&pool)
                .await
                .unwrap_or_default()
        }
    });

    let current_all_tags: Vec<String> =
        all_tags
            .read_unchecked()
            .as_ref()
            .map(|tags| {
                tags.iter()
                    .map(|tag| tag.name.clone())
                    .collect()
            })
            .unwrap_or_default();
    
    let add_tag =
        Callback::new({

            let pool =
                pool.clone();

            let mut refresh =
                refresh_counter;

            let selected_media_signal =
                selected_media;

            move |tag_name: String| {

                let pool =
                    pool.clone();

                let selected =
                    selected_media_signal();

                spawn(async move {

                    if let Some(media) = selected {

                        let _ =
                            sqlite::assign_tag(
                                &pool,
                                &media.path,
                                &tag_name,
                            )
                            .await;

                        let current =
                            refresh();

                        refresh.set(
                            current + 1
                        );
                    }
                });
            }
        });
       
    let assign_tag =
        Callback::new({

            let pool =
                pool.clone();

            let mut refresh =
                refresh_counter;

            let selected_media_signal =
                selected_media;

            move |tag_name: String| {

                let pool =
                    pool.clone();

                let selected =
                    selected_media_signal();

                spawn(async move {

                    if let Some(media) = selected {

                        let _ =
                            sqlite::assign_tag(
                                &pool,
                                &media.path,
                                &tag_name,
                            )
                            .await;

                        let current =
                            refresh();

                        refresh.set(
                            current + 1
                        );
                    }
                });
            }
        });

    let remove_tag =
        Callback::new({

            let pool =
                pool.clone();

            let mut refresh =
                refresh_counter;

            let selected_media_signal =
                selected_media;

            move |tag_name: String| {

                let pool =
                    pool.clone();

                let selected =
                    selected_media_signal();

                spawn(async move {

                    if let Some(media) = selected {

                        let _ =
                            sqlite::unassign_tag(
                                &pool,
                                &media.path,
                                &tag_name,
                            )
                            .await;

                        let current =
                            refresh();

                        refresh.set(
                            current + 1
                        );
                    }
                });
            }
        });
    

    
    let mut thumb_size =
        use_signal(|| 180);

    let pool_for_settings =
        pool.clone();

    

    let analyze_folder_batch = Callback::new({
        let pool = pool.clone();
        let mut refresh = refresh_counter;
        let selected_media = selected_media;
        let mut current_analysis = current_analysis;

        move |folder_path: String| {
            let pool = pool.clone();

            spawn(async move {
                println!("Analyse dossier {}", folder_path);

                let medias = sqlite::get_unanalyzed_media_in_folder(&pool, &folder_path, 100)
                    .await
                    .unwrap_or_default();

                println!("{} médias à analyser", medias.len());

                for media in medias {
                    println!("Analyse {}", media.filename);

                    match AnalysisService::reanalyze(&pool, media.id, &media.path, &media.media_type).await {
                        Ok(result) => {
                            // met à jour le panneau de droite si ce média est affiché
                            if selected_media.peek().as_ref().map(|m| m.id) == Some(media.id) {
                                current_analysis.set(Some(result));
                            }
                            // recharge compteur, liste et statistiques
                            refresh += 1;
                        }
                        Err(e) => eprintln!("Échec sur {} : {e}", media.filename),
                    }
                }

                println!("Batch terminé");
            });
        }
    });

    let pool_for_sort_settings =
        pool.clone();

    let pool_for_favorites_settings =
        pool.clone();

    let pool_for_thumbnail_settings =
        pool.clone();

    

    let change_sort =
        Callback::new({

            let mut sort_mode =
                sort_mode;

            let pool =
                pool_for_sort_settings.clone();

            move |value: String| {
                println!("tri par: {}",value);
                sort_mode.set(value.clone());

                let pool =
                    pool.clone();

                spawn(async move {

                    let _ =
                        sqlite::set_setting(
                            &pool,
                            "sort_mode",
                            &value,
                        )
                        .await;
                });
            }
        });

    let change_search =
        Callback::new({

            let mut search_text =
                search_text;

            move |value: String| {

                search_text.set(value);
            }
        });

    let change_thumbnail_size =
        Callback::new({

            let mut thumb_size =
                thumb_size;

            let pool =
                pool_for_thumbnail_settings.clone();

            move |value: i32| {

                thumb_size.set(value);

                let pool =
                    pool.clone();

                spawn(async move {

                    let _ =
                        sqlite::set_setting(
                            &pool,
                            "thumbnail_size",
                            &value.to_string(),
                        )
                        .await;
                });
            }
        }); */

    /* let toggle_favorites =
        Callback::new({

            let mut show_favorites =
                show_favorites;

            let pool =
                pool_for_favorites_settings.clone();

            move |_| {

                let value =
                    !show_favorites();

                show_favorites.set(value);

                let pool =
                    pool.clone();

                spawn(async move {

                    let _ =
                        sqlite::set_setting(
                            &pool,
                            "show_favorites",
                            if value { "1" } else { "0" },
                        )
                        .await;
                });
            }
        }); */
    
    
    /* let sidebar_width =
        use_signal(|| 220);
    
    let details_width =
        use_signal(|| 300);

    let change_sidebar_width =
        Callback::new({

            let mut sidebar_width =
                sidebar_width;

            move |value: i32| {

                sidebar_width.set(value);
            }
        });

    let change_details_width =
        Callback::new({

            let mut details_width =
                details_width;

            move |value: i32| {

                details_width.set(value);
            }
        });
    
    let view_mode =
        use_signal(|| "grid".to_string());

    let change_view_mode =
        Callback::new({

            let mut view_mode =
                view_mode;

            move |value: String| {

                view_mode.set(value);
            }
        });

    let ai_loading =
        use_signal(|| false);

    let analyze_current_media =
        Callback::new({
            let pool = pool.clone();
            let mut refresh = refresh_counter; // AJOUT
            let selected_media = selected_media;
            let mut current_analysis = current_analysis;
            let mut ai_loading = ai_loading;

            move |_| {
                println!("🟢 Bouton Analyser cliqué");
                let Some(media) = selected_media() else {
                    return;
                };
                println!("🟢 Réanalyse de {}", media.filename);
                ai_loading.set(true);

                let pool = pool.clone();

                spawn(async move {
                    match AnalysisService::reanalyze(&pool, media.id, &media.path, &media.media_type).await {
                        Ok(result) => {
                            current_analysis.set(Some(result));
                            refresh += 1; // AJOUT
                        }
                        Err(error) => eprintln!("Erreur IA: {}", error),
                    }

                    ai_loading.set(false);
                });
            }
        });
    let analyze_folder =
        Callback::new({
            let pool = pool.clone();
            let mut refresh = refresh_counter; // AJOUT

            move |folder_path: String| {
                let pool = pool.clone();

                spawn(async move {
                    println!("Analyse IA dossier : {}", folder_path);

                    let media_list = sqlite::get_visible_media(&pool)
                        .await
                        .unwrap_or_default();

                    for media in media_list {
                        if !media.path.starts_with(&folder_path) || media.has_ai_analysis {
                            continue;
                        }

                        println!("Analyse {}", media.filename);

                        
                        match AnalysisService::reanalyze(&pool, media.id, &media.path, &media.media_type).await {
                            Ok(_) => refresh += 1,
                            Err(e) => eprintln!("Échec sur {} : {e}", media.filename),
                        }
                    }

                    println!("Analyse terminée");
                });
            }
        });





    let toggle_category =
        Callback::new({

            let mut selected_categories =
                selected_categories;

            move |(category, checked): (String,bool)| {

                let mut current =
                    selected_categories();

                if checked {

                    if !current.contains(
                        &category
                    ) {

                        current.push(
                            category
                        );
                    }

                } else {

                    current.retain(
                        |c| c != &category
                    );
                }

                selected_categories
                    .set(current);
            }
        });

    let categories =
        categories_resource
            .read_unchecked()
            .as_ref()
            .cloned()
            .unwrap_or_default();

    let category_view_models =
        categories
            .into_iter()
            .map(|c| CategoryViewModel {

                name: c.name,

                count: c.count,
            })
            .collect::<Vec<_>>(); */
    
    let mut bottom_height = use_signal(|| 250.0_f64);
    // (position Y de départ, hauteur de départ) pendant un drag
    let mut drag = use_signal(|| None::<(f64, f64)>);
    
    rsx! {

       document::Style {
            {APP_CSS.as_str()}
        }

        div {
            
            class: if drag().is_some() { "main-panel dragging" } else { "main-panel" },
            onmousemove: move |e| {
                if let Some((start_y, start_h)) = drag() {
                    let y = e.client_coordinates().y;
                    // monter la souris agrandit le panneau du bas
                    bottom_height.set((start_h + (start_y - y)).max(100.0));
                }
            },
            onmouseup: move |_| drag.set(None),
            onmouseleave: move |_| drag.set(None),
            div { class: "header-panel", "contenu du header" }
           /*  class: "main-panel", */
            TopPanel {}
            div {
                class: "splitter",
                onmousedown: move |e| {
                    e.prevent_default();
                    drag.set(Some((e.client_coordinates().y, bottom_height())));
                },
            }
            div {
            class: "bottom-panel",
            style: "height: {bottom_height}px;",
            "contenu du panel bas"
            }
        }
        
        /* div {
                class: "top-panel",
                
                

                   

                    // Ligne 1
                    
                    h1 { "Rust Media Library" }
                        
                        
                        Toolbar {

                            sort_mode:
                                sort_mode(),

                            search_text:
                                search_text(),

                            show_favorites:
                                show_favorites(),

                            thumbnail_size:
                                thumb_size(),

                            sidebar_width:
                                sidebar_width(),

                            details_width:
                                details_width(),

                            on_sort_change:
                                change_sort,

                            on_search_change:
                                change_search,

                            on_favorites_toggle:
                                toggle_favorites,

                            on_thumbnail_size_change:
                                change_thumbnail_size,

                            on_sidebar_width_change:
                                change_sidebar_width,

                            on_details_width_change:
                                change_details_width,

                            view_mode:
                                view_mode(),

                            on_view_mode_change:
                                change_view_mode,

                            categories:
                                category_view_models,

                            selected_categories:
                                selected_categories(),

                            on_category_toggle:
                                toggle_category,
                        }
                        
                    
                        
                
            }
        // Base
        div {
            class: "app-layout",
            style: format!(
                "--thumb-size:{}px;",
                thumb_size()
            ),
            // TOP
            
            // Left column
            div {
                class: "sidebar",
                
                if let Some(Some(stats)) =
                    &*stats.read_unchecked()
                {
                    StatisticsPanel {

                        total_media:
                            stats.total_media,

                        total_images:
                            stats.total_images,

                        total_videos:
                            stats.total_videos,

                        total_favorites:
                            stats.total_favorites,

                        total_tags:
                            stats.total_tags,

                        total_size:
                            stats.total_size,
                    }
                }
                // Both buttons
                div {
                    class: "toolbar-actions",
                    button {
                        class: "toolbar-button",
                        onclick: {

                            let pool = pool_for_rescan.clone();

                            let mut refresh =
                                refresh_counter;

                            move |_| {

                                if let Some(folder) =
                                    rfd::FileDialog::new()
                                        .pick_folder()
                                {

                                    let folder =
                                        folder.to_string_lossy()
                                            .to_string();

                                    let pool =
                                        pool.clone();

                                    spawn(async move {

                                        if let Err(e) =
                                            sqlite::add_folder(
                                                &pool,
                                                &folder,
                                            )
                                            .await
                                        {

                                            eprintln!(
                                                "Erreur ajout dossier : {}",
                                                e
                                            );

                                        } else {

                                            println!(
                                                "Dossier ajouté : {}",
                                                folder
                                            );

                                            let _ =
                                                library_service::rescan_library(
                                                    &pool,
                                                    &folder,
                                                    |_current, _total| {},
                                                )
                                                .await;

                                            let current =
                                                refresh();

                                            refresh.set(
                                                current + 1
                                            );
                                        }
                                    });
                                }
                            }
                        },

                        "📁 Ajouter "
                    }

                    button {
                        class: "toolbar-button",

                        onclick: {
                            let pool = pool_for_rescan.clone();

                            let mut refresh_handle =
                                refresh_counter;

                            let mut progress_handle =
                                scan_progress;

                            let mut scan_handle =
                                is_scanning;

                            move |_| {

                                scan_handle.set(true);
                                progress_handle.set((0, 1));

                                let pool = pool.clone();

                                spawn(async move {

                                    let result =
                                        library_service::rescan_all_folders(
                                            &pool,
                                            move |current, total| {
                                                progress_handle
                                                    .set((current, total));
                                            }
                                        )
                                        .await;

                                    if let Err(e) = result {
                                        eprintln!(
                                            "Erreur rescan : {}",
                                            e
                                        );
                                    }

                                    scan_handle.set(false);

                                    let current = refresh_handle();
                                    refresh_handle.set(current + 1);
                                });
                            }
                        },

                        "🔄"
                    }
                }

                // Folders monitored                            
                if let Some(folder_list)
                    = &*folders.read_unchecked()
                {
                    FoldersPanel {

                        folders: folder_list
                            .iter()
                            .map(|f| FolderViewModel {

                                path:
                                    f.path.clone(),

                                enabled:
                                    f.enabled,

                                media_count:
                                    f.media_count,

                                unanalyzed_count: 
                                    f.unanalyzed_count,
                            })
                            .collect(),

                        on_toggle:
                            toggle_folder,

                        on_delete:
                            delete_folder,

                        on_analyze:
                            analyze_folder,

                         on_batch_analyze:
                            analyze_folder_batch,
                    }

                }

                // Progress scan
                if is_scanning() {

                    div {
                        class: "scan-panel",
                        

                        p {
                            "🔄 Scan en cours..."
                        }

                        p {
                            class: "scan-progress",
                            "{scan_progress().0} / {scan_progress().1}"
                        }

                        progress {
                            class: "progress-bar",
                            max: "{scan_progress().1}",
                            value: "{scan_progress().0}",

                        }
                    }
                }
                
                // Tags list
                if let Some(tags) =
                    &*tags_panel.read_unchecked()
                {
                    TagsPanel {

                        tags: tags
                            .iter()
                            .map(|tag| TagViewModel {

                                name:
                                    tag.name.clone(),

                                count:
                                    tag.count,
                            })
                            .collect(),

                        selected_tag:
                            selected_tag(),

                        on_select:
                            select_tag,

                        on_clear:
                            clear_tag_filter,
                    }
                } 
            }
            // Media grid CENTER PANEL
            div {
                class: "main-panel",
                
                // Order thumbs list & filter & bookmark                           
                
                h2 {
                    class: "panel-title",
                    "Bibliothèque"
                }
                if !medias_sorted.is_empty() {
                    
                    MediaGrid {

                        medias:
                            medias_filtered.clone(),

                        tagged_paths:
                            tagged_paths.clone(),

                        search_text:
                            search_text(),

                        selected_tag:
                            selected_tag(),

                        favorites_only:
                            show_favorites(),

                        selected_media:
                            selected_media(),

                        on_select:
                            select_media,

                        view_mode:
                            view_mode(),

                    }

                } else {

                    p {
                        "Chargement..."
                    }
                }
            }

   
                                    
            // RIGHT PANEL
            // Panneau de détails
            DetailsPanel {

                media:
                    selected_media(),

                media_tags:
                    current_tags,

                all_tags:
                    current_all_tags,

                on_toggle_favorite:
                    toggle_favorite,

                on_add_tag:
                    add_tag,

                on_assign_tag:
                    assign_tag,

                on_remove_tag:
                    remove_tag,

                ai_analysis:
                    current_analysis(),

                ai_loading:
                    ai_loading(),

                on_analyze:
                    analyze_current_media,

            }
                                        
              
        }*/
        
    } 
}

