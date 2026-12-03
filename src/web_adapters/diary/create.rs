use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_404, response_500};
use chrono::NaiveDate;
use common::db::Db;
use entities::{user_relations_userrelation::UserRelationId, users_user};

use diary::create::{create_diary, CreateDiaryRequest as UseCaseParam, DiaryCreateError};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct CreateDiaryRequest {
    pub user_relation_id: UserRelationId,
    pub entry: String,
    pub date: NaiveDate,
    pub tag_ids: Vec<Uuid>,
}
impl Into<UseCaseParam> for CreateDiaryRequest {
    fn into(self) -> UseCaseParam {
        UseCaseParam {
            user_relation_id: self.user_relation_id,
            entry: self.entry,
            date: self.date,
            tag_ids: self.tag_ids,
        }
    }
}

#[post("/")]
async fn create_diary_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    params: Json<CreateDiaryRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match create_diary(user.into_inner(), &db, params.into_inner().into()).await {
            Ok(diary) => HttpResponse::Created().json(diary),
            Err(e) => match e {
                DiaryCreateError::UserRelationNotFound() => response_404(e),
                DiaryCreateError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
