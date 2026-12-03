use actix_web::{
    get,
    web::{Data, Query, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_404, response_500};
use common::db::Db;
use entities::{user_relations_userrelation::UserRelationId, users_user};

use diary_tag::list::{list_diary_tags, DiaryTagListError, ListDiaryTagsQuery as UseCaseParam};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ListDiaryTagsQuery {
    pub user_relation_id: UserRelationId,
}
impl Into<UseCaseParam> for ListDiaryTagsQuery {
    fn into(self) -> UseCaseParam {
        UseCaseParam { user_relation_id: self.user_relation_id }
    }
}

#[get("/")]
async fn list_diary_tags_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    query: Query<ListDiaryTagsQuery>,
) -> HttpResponse {
    match user {
        Some(user) => match list_diary_tags(user.into_inner().id, query.into_inner().into(), &db).await {
            Ok(tags) => HttpResponse::Ok().json(tags),
            Err(e) => match e {
                DiaryTagListError::UserRelationNotFound() => response_404(e),
                _ => response_500(e),
            },
        },
        None => response_401(),
    }
}
