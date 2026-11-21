use actix_web::{
    post,
    web::{Data, Json, Path, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_404, response_500};
use base::settings::types::Settings;
use common::db::Db;
use domain_services::{web_push::WebPushService, wish_reply::WishReplyService};
use entities::users_user;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use wish::reply::{reply, WishReplyError, WishReplyRequest as UseCaseParam};

#[derive(Deserialize, Serialize, Debug)]
struct PathParam {
    wish_id: Uuid,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct WishReplyRequest {
    pub description: String,
}
impl Into<UseCaseParam> for WishReplyRequest {
    fn into(self) -> UseCaseParam {
        UseCaseParam { description: self.description }
    }
}

#[post("/{wish_id}/reply/")]
async fn wish_reply_endpoint(
    db: Data<Db>,
    settings: Data<Settings>,
    user: Option<ReqData<users_user::Model>>,
    path_param: Path<PathParam>,
    params: Json<WishReplyRequest>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match reply(
                user.into_inner(),
                path_param.wish_id,
                params.into_inner().into(),
                WishReplyService::init(&db),
                WebPushService::init(&db),
                &settings,
            )
            .await
            {
                Ok(res) => HttpResponse::Created().json(res),
                Err(e) => match e {
                    WishReplyError::NotFound(_) => response_404(e.to_string()),
                    WishReplyError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
