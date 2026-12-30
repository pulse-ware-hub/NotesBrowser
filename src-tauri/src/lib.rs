mod ai;
mod attachments;
mod commands;
mod md_import;
mod models;
mod store;

use std::sync::Mutex;

use rusqlite::Connection;
use tauri::menu::{Menu, MenuItem, SubmenuBuilder};
use tauri::{Emitter, Manager};

use commands::Db;

/// Menu par défaut de Tauri, dont l'entrée « About » est remplacée par un élément personnalisé.
fn install_menu(app: &tauri::App) -> tauri::Result<()> {
    let handle = app.handle();
    let about = MenuItem::with_id(handle, "about", "About Notes Browser", true, None::<&str>)?;
    // « Quitter » ferme la fenêtre (au lieu de tuer l'app) : la saisie en cours est d'abord enregistrée.
    let quit = MenuItem::with_id(handle, "quit", "Quit Notes Browser", true, Some("CmdOrCtrl+Q"))?;
    let app_menu = SubmenuBuilder::new(handle, "Notes Browser")
        .item(&about)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .item(&quit)
        .build()?;
    let menu = Menu::new(handle)?;
    menu.append(&app_menu)?;
    // Fichier, Édition, Présentation, Fenêtre… : ceux de Tauri, inchangés (le 1er est l'ancien menu de l'app).
    for item in Menu::default(handle)?.items()?.into_iter().skip(1) {
        menu.append(&item)?;
    }
    app.set_menu(menu)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol(attachments::SCHEME, |ctx, request| {
            attachments::serve(&ctx.app_handle().state::<attachments::Attachments>().0, &request)
        })
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let conn = Connection::open(dir.join("notesbrowser.db"))?;
            store::init(&conn)?;
            store::seed_starter_folders(&conn)?;
            // Corbeille : purge automatique au démarrage (30 jours).
            store::purge_old_trash(&conn)?;
            let images = dir.join("attachments");
            attachments::purge_orphans(&conn, &images, None)?;
            app.manage(attachments::Attachments(images));
            app.manage(Db(Mutex::new(conn)));
            install_menu(app)?;
            Ok(())
        })
        .on_menu_event(|app, event| {
            if event.id() == "quit" {
                match app.get_webview_window("main") {
                    Some(win) => {
                        let _ = win.close();
                    }
                    None => app.exit(0),
                }
            }
            // « About Notes Browser » du menu de l'application → notre fenêtre « À propos » (icône, auteur, version).
            if event.id() == "about" {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
                let _ = app.emit("open-about", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_folders,
            commands::create_folder,
            commands::rename_folder,
            commands::set_folder_icon,
            commands::move_folder,
            commands::reorder_folders,
            commands::reorder_prompts,
            commands::delete_folder,
            commands::list_prompts,
            commands::get_prompt,
            commands::create_prompt,
            commands::update_prompt,
            commands::trash_prompt,
            commands::restore_prompt,
            commands::delete_prompt_forever,
            commands::empty_trash,
            commands::duplicate_prompt,
            commands::mark_used,
            commands::list_versions,
            commands::restore_version,
            commands::counts,
            commands::export_to_file,
            commands::import_from_file,
            commands::import_markdown,
            commands::add_attachment,
            commands::list_tags,
            commands::export_markdown,
            commands::export_csv,
            ai::ai_settings,
            ai::ai_save_settings,
            ai::ai_set_key,
            ai::ai_delete_key,
            ai::ai_test,
            ai::ai_transform,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Notes Browser");
}
