use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use base::{
    errors::error_responses::{response_401, response_500},
    settings::types::Settings,
};
use common::db::Db;
use db_adapters::web_push_subscription::WebPushSubscriptionMutation;
use entities::users_user;

use web_push_subscription::create::{create_web_push_subscription, WebPushSubscriptionCreateRequest};

#[tracing::instrument(skip(
    db, user, req
))]
#[post("")]
pub async fn create_web_push_subscription_endpoint(
    db: Data<Db>,
    settings: Data<Settings>,
    user: Option<ReqData<users_user::Model>>,
    req: Json<WebPushSubscriptionCreateRequest>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match create_web_push_subscription(
                user.into_inner(),
                &settings,
                req.into_inner(),
                WebPushSubscriptionMutation { db: &db.db },
            )
            .await
            {
                Ok(res) => HttpResponse::Created().json(res),
                Err(e) => response_500(e),
            }
        }
        None => response_401(),
    }
}
