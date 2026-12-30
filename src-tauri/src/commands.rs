use tauri::{AppHandle, State, ipc::Channel};
use zar_rules::{About, Character, Class, Gender, Species};
use zar_session::{FightAction, Heir, JournalEdit, PlayerView};
use zar_storage::{AdventureInfo, Settings};

use crate::{
    error::AppError,
    service::{FoughtTurn, LiveMessage, OpenAdventure, PlayedTurn, Service, Setup, random_name as draw_name},
    update,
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
    species: Species,
    class: Class,
    about: About,
) -> Result<i64, AppError> {
    app.service()?.create(&title, &premise, &character_name, (species, class), about)
}

/// What a new character would be, so that the choice can be shown.
#[tauri::command(async)]
pub fn new_character(species: Species, class: Class, level: u8) -> Character {
    Character::at_level("", species, class, level)
}

#[tauri::command(async)]
pub fn open_adventure(app: State<'_, App>, id: i64) -> Result<OpenAdventure, AppError> {
    app.service()?.open(id)
}

#[tauri::command(async)]
pub fn edit_journal(app: State<'_, App>, id: i64, edit: JournalEdit) -> Result<PlayerView, AppError> {
    app.service()?.edit_journal(id, edit)
}

#[tauri::command(async)]
pub fn wear(app: State<'_, App>, id: i64, item: String, on: bool) -> Result<PlayerView, AppError> {
    app.service()?.wear(id, &item, on)
}

#[tauri::command(async)]
pub fn succeed(app: State<'_, App>, id: i64, heir: Heir) -> Result<PlayerView, AppError> {
    app.service()?.succeed(id, heir)
}

#[tauri::command(async)]
pub fn fight(app: State<'_, App>, id: i64, action: FightAction) -> Result<FoughtTurn, AppError> {
    app.service()?.fight(id, &action)
}

#[tauri::command]
pub fn random_name(gender: Gender) -> String {
    draw_name(gender)
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<String>, AppError> {
    update::newer(update::GITHUB, &app.package_info().version).await
}

#[tauri::command(async)]
pub fn open_download() -> Result<(), AppError> {
    tauri_plugin_opener::open_url(update::DOWNLOAD, None::<&str>).map_err(|_| AppError::new("browser"))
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
