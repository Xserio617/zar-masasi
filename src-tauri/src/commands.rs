use tauri::{State, ipc::Channel};
use zar_session::{JournalEdit, PlayerView};
use zar_storage::{AdventureInfo, Settings};

use crate::{
    error::AppError,
    service::{LiveMessage, OpenAdventure, PlayedTurn, Service, Setup},
};

/// Holds the error instead when the database could not be opened, so that the
/// window can say why.
pub struct App(pub Result<Service, AppError>);

impl App {
    fn service(&self) -> Result<&Service, AppError> {
        self.0.as_ref().map_err(|e| *e)
    }
}

#[tauri::command(async)]
pub fn get_setup(app: State<'_, App>) -> Result<Setup, AppError> {
    app.service()?.setup()
}

#[tauri::command(async)]
pub fn save_setup(app: State<'_, App>, settings: Settings, key: Option<String>) -> Result<(), AppError> {
    app.service()?.save_setup(settings, key)
}

#[tauri::command]
pub async fn test_connection(
    app: State<'_, App>,
    settings: Settings,
    key: Option<String>,
) -> Result<&'static str, AppError> {
    app.service()?.test(&settings, key).await
}

#[tauri::command(async)]
pub fn list_adventures(app: State<'_, App>) -> Result<Vec<AdventureInfo>, AppError> {
    app.service()?.list()
}

#[tauri::command(async)]
pub fn create_adventure(
    app: State<'_, App>,
    title: String,
    premise: String,
    character_name: String,
) -> Result<i64, AppError> {
    app.service()?.create(&title, &premise, &character_name)
}

#[tauri::command(async)]
pub fn open_adventure(app: State<'_, App>, id: i64) -> Result<OpenAdventure, AppError> {
    app.service()?.open(id)
}

#[tauri::command(async)]
pub fn move_to(app: State<'_, App>, id: i64, x: usize, y: usize) -> Result<PlayerView, AppError> {
    app.service()?.move_to(id, x, y)
}

#[tauri::command(async)]
pub fn edit_journal(app: State<'_, App>, id: i64, edit: JournalEdit) -> Result<PlayerView, AppError> {
    app.service()?.edit_journal(id, edit)
}

#[tauri::command]
pub async fn take_turn(
    app: State<'_, App>,
    id: i64,
    text: String,
    channel: Channel<LiveMessage>,
) -> Result<PlayedTurn, AppError> {
    let service = app.service()?;
    let model = service.saved_model()?;
    // A closed window must not stop the turn from being saved.
    service.play(id, &text, &*model, &|message| _ = channel.send(message)).await
}
