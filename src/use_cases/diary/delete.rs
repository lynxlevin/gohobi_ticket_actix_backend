use common::db::Db;
use domain_services::diary::{DiaryService, DiaryServiceError, DiaryServiceMutation};
use entities::users_user;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DiaryDeleteError {
    #[error("Diary not found.")]
    DiaryNotFound(),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DiaryServiceError> for DiaryDeleteError {
    fn from(e: DiaryServiceError) -> Self {
        match e {
            DiaryServiceError::DiaryNotFound() => Self::DiaryNotFound(),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        diary_id = diary_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_diary<'a>(user: users_user::Model, db: &Db, diary_id: Uuid) -> Result<(), DiaryDeleteError> {
    let diary_service = DiaryService::init(db);
    diary_service.delete(user.id, diary_id).await?;

    Ok(())
}
