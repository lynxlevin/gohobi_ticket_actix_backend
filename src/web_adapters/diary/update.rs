use actix_web::{
    put,
    web::{Data, Json, Path, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_404, response_500};
use chrono::NaiveDate;
use common::db::Db;
use entities::users_user;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use diary::update::{update_diary, DiaryUpdateError, UpdateDiaryRequest as UseCaseParam};

#[derive(Deserialize, Serialize, Debug)]
struct PathParam {
    diary_id: Uuid,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct UpdateDiaryRequest {
    pub entry: String,
    pub date: NaiveDate,
    pub tag_ids: Vec<Uuid>,
}
impl Into<UseCaseParam> for UpdateDiaryRequest {
    fn into(self) -> UseCaseParam {
        UseCaseParam { entry: self.entry, date: self.date, tag_ids: self.tag_ids }
    }
}

#[put("/{diary_id}/")]
async fn update_diary_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    path_param: Path<PathParam>,
    req_param: Json<UpdateDiaryRequest>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match update_diary(
                user.into_inner(),
                &db,
                path_param.diary_id,
                req_param.into_inner().into(),
            )
            .await
            {
                Ok(diary) => HttpResponse::Ok().json(diary),
                Err(e) => match e {
                    DiaryUpdateError::DiaryNotFound() | DiaryUpdateError::UserRelationNotFound() => {
                        response_404(e)
                    }
                    DiaryUpdateError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
