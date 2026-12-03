use chrono::NaiveDate;
use common::db::Db;
use domain_services::diary::{DiaryCreateParams, DiaryService, DiaryServiceError, DiaryServiceMutation};
use entities::{user_relations_userrelation::UserRelationId, users_user};
use thiserror::Error;
use uuid::Uuid;

use crate::response_types::DiaryVisible;

#[derive(Debug, Error)]
pub enum DiaryCreateError {
    #[error("UserRelation not found.")]
    UserRelationNotFound(),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DiaryServiceError> for DiaryCreateError {
    fn from(e: DiaryServiceError) -> Self {
        match e {
            DiaryServiceError::UserRelationNotFound() => Self::UserRelationNotFound(),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

pub struct CreateDiaryRequest {
    pub user_relation_id: UserRelationId,
    pub entry: String,
    pub date: NaiveDate,
    pub tag_ids: Vec<Uuid>,
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        req_params.user_relation_id = req_params.user_relation_id.to_string(),
        req_params.entry.len = req_params.entry.len(),
        req_params.date = req_params.date.to_string(),
        req_params.tag_ids.len = req_params.tag_ids.len(),
    ),
    skip_all
)]
pub async fn create_diary<'a>(
    user: users_user::Model,
    db: &Db,
    req_params: CreateDiaryRequest,
) -> Result<DiaryVisible, DiaryCreateError> {
    let diary_service = DiaryService::init(db);
    let diary = diary_service
        .create(DiaryCreateParams {
            entry: req_params.entry,
            date: req_params.date,
            creator_id: user.id,
            user_relation_id: req_params.user_relation_id,
            tag_ids: req_params.tag_ids.clone(),
        })
        .await?;

    Ok(diary.into())
}
