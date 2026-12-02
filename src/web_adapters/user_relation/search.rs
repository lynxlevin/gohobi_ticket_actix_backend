use actix_web::{
    post,
    web::{Data, Json, Path, ReqData},
    HttpResponse,
};
use base::errors::{
    error_responses::{response_401, response_404, response_500},
    use_case_errors::UseCaseError,
};
use common::db::Db;
use db_adapters::user_relation::UserRelationQuery;
use domain_services::ticket::TicketService;
use entities::{user_relations_userrelation::UserRelationId, users_user};
use serde::{Deserialize, Serialize};

use user_relation::search::{search, SearchRequest as UseCaseParam};

#[derive(Deserialize, Serialize, Debug)]
struct PathParam {
    user_relation_id: UserRelationId,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchRequest {
    pub text: String,
}
impl Into<UseCaseParam> for SearchRequest {
    fn into(self) -> UseCaseParam {
        UseCaseParam { text: self.text }
    }
}

#[tracing::instrument(skip(
    db, user
))]
#[post("/{user_relation_id}/search/")]
async fn search_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    path_param: Path<PathParam>,
    params: Json<SearchRequest>,
) -> HttpResponse {
    match user {
        Some(user) => {
            let user_relation_query = UserRelationQuery { db: &db.db };
            match search(
                user.into_inner(),
                path_param.user_relation_id,
                params.into_inner().into(),
                user_relation_query,
                TicketService::init(&db),
                &db,
            )
            .await
            {
                Ok(res) => HttpResponse::Ok().json(res),
                Err(e) => match e {
                    UseCaseError::NotFound => response_404("UserRelation not found."),
                    _ => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
