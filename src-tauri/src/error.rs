use serde::Serialize;
use zar_ai::AiError;
use zar_rules::RuleError;
use zar_session::{EditError, FightError, HeirError, TurnError};
use zar_storage::StoreError;

/// What the interface gets when something fails: a code it has a text for.
/// Details stay out because some of them could carry private data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AppError {
    pub code: &'static str,
}

impl AppError {
    pub const fn new(code: &'static str) -> Self {
        Self { code }
    }
}

impl From<AiError> for AppError {
    fn from(e: AiError) -> Self {
        Self::new(match e {
            AiError::InvalidKey => "invalid_key",
            AiError::ModelNotFound => "model_not_found",
            AiError::RateLimited => "rate_limited",
            AiError::NoCredit => "no_credit",
            AiError::Overloaded => "overloaded",
            AiError::BadRequest => "bad_request",
            AiError::Network => "network",
            AiError::BadResponse => "bad_response",
            AiError::InsecureUrl => "insecure_url",
        })
    }
}

impl From<TurnError> for AppError {
    fn from(e: TurnError) -> Self {
        Self::new(match e {
            TurnError::EmptyInput => "empty_input",
            TurnError::InputTooLong => "input_too_long",
            TurnError::CharacterDead => "character_dead",
            TurnError::Fighting => "fight_in_progress",
            TurnError::Ai(e) => return e.into(),
            TurnError::ToolLimit => "tool_limit",
            TurnError::NoDecision => "no_decision",
            TurnError::Truncated => "truncated",
            TurnError::Refused => "refused",
            TurnError::EmptyReply => "empty_reply",
        })
    }
}

impl From<FightError> for AppError {
    fn from(_: FightError) -> Self {
        Self::new("not_now")
    }
}

impl From<HeirError> for AppError {
    fn from(e: HeirError) -> Self {
        Self::new(match e {
            HeirError::NoName => "empty_input",
            HeirError::NameTaken => "name_taken",
            HeirError::Alive | HeirError::NobodyLeft | HeirError::NotFound => "not_now",
        })
    }
}

impl From<EditError> for AppError {
    fn from(e: EditError) -> Self {
        Self::new(match e {
            EditError::NotFound => "no_record",
            EditError::Empty => "empty_input",
            EditError::TooLong => "input_too_long",
        })
    }
}

/// Only dressing the character can fail like this here.
impl From<RuleError> for AppError {
    fn from(e: RuleError) -> Self {
        Self::new(if e == RuleError::NotInBag { "no_record" } else { "not_wearable" })
    }
}

impl From<StoreError> for AppError {
    fn from(e: StoreError) -> Self {
        Self::new(match e {
            StoreError::NotFound => "not_found",
            StoreError::NewerVersion => "newer_version",
            StoreError::Db(_) | StoreError::Corrupt => "storage",
        })
    }
}
