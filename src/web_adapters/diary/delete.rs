use actix_web::{
    delete,
    web::{Data, Path, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_404, response_500};
use common::db::Db;
use diary::delete::{delete_diary, DiaryDeleteError};
use entities::users_user;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize, Debug)]
struct PathParam {
    diary_id: Uuid,
}

#[delete("/{diary_id}/")]
async fn delete_diary_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => match delete_diary(user.into_inner(), &db, path_param.diary_id).await {
            Ok(diary) => HttpResponse::NoContent().json(diary),
            Err(e) => match e {
                DiaryDeleteError::DiaryNotFound() => response_404(e),
                DiaryDeleteError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
