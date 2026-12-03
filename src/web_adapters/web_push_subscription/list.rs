use actix_web::{
    get,
    web::{Data, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_500};
use common::db::Db;
use db_adapters::web_push_subscription::WebPushSubscriptionQuery;
use entities::users_user;

use web_push_subscription::list::list_web_push_subscription;

#[tracing::instrument(skip(
    db, user
))]
#[get("")]
pub async fn list_web_push_subscription_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match list_web_push_subscription(user.into_inner(), WebPushSubscriptionQuery::init_query(&db)).await {
                Ok(res) => HttpResponse::Ok().json(res),
                Err(e) => response_500(e),
            }
        }
        None => response_401(),
    }
}
