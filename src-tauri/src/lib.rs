mod commands;
mod error;
pub mod keys;
pub mod service;
pub mod update;

use std::fs;

use tauri::Manager;
use zar_storage::Store;

use crate::{error::AppError, keys::SystemVault, service::Service};

fn open_service(app: &tauri::App) -> Result<Service, AppError> {
    let storage = |_| AppError::new("storage");
    let folder = app.path().app_data_dir().map_err(|_| AppError::new("storage"))?;
    fs::create_dir_all(&folder).map_err(storage)?;
    let store = Store::open(&folder.join("zar-masasi.db"))?;
    Ok(Service::new(store, Box::new(SystemVault)))
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let service = open_service(app);
            app.manage(commands::App(service));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_setup,
            commands::save_setup,
            commands::test_connection,
            commands::list_adventures,
            commands::create_adventure,
            commands::new_character,
            commands::open_adventure,
            commands::edit_journal,
            commands::wear,
            commands::succeed,
            commands::fight,
            commands::random_name,
            commands::check_update,
            commands::open_download,
            commands::take_turn,
        ])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
