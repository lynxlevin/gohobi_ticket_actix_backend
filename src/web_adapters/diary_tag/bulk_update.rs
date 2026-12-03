use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_400, response_401, response_404, response_500};
use common::db::Db;
use entities::{user_relations_userrelation::UserRelationId, users_user};

use diary_tag::bulk_update::{
    bulk_update_diary_tags, BulkUpdateDiaryTagInput as UseCaseDiaryTagInput,
    BulkUpdateDiaryTagRequest as UseCaseParam, DiaryTagBulkUpdateError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct BulkUpdateDiaryTagInput {
    pub id: Option<Uuid>,
    pub text: String,
    pub sort_no: i32,
}
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct BulkUpdateDiaryTagRequest {
    pub diary_tags: Vec<BulkUpdateDiaryTagInput>,
    pub user_relation_id: UserRelationId,
}
impl Into<UseCaseParam> for BulkUpdateDiaryTagRequest {
    fn into(self) -> UseCaseParam {
        UseCaseParam {
            diary_tags: self
                .diary_tags
                .into_iter()
                .map(|dt| UseCaseDiaryTagInput { id: dt.id, text: dt.text, sort_no: dt.sort_no })
                .collect(),
            user_relation_id: self.user_relation_id,
        }
    }
}

#[post("/bulk_update/")]
async fn bulk_update_diary_tags_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    params: Json<BulkUpdateDiaryTagRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match bulk_update_diary_tags(user.into_inner(), params.into_inner().into(), &db).await {
            Ok(tags) => HttpResponse::Ok().json(tags),
            Err(e) => match e {
                DiaryTagBulkUpdateError::UserRelationNotFound() => response_404(e),
                DiaryTagBulkUpdateError::InvalidInput(_) => response_400(&e.to_string()),
                DiaryTagBulkUpdateError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
