use actix_web::{
    delete,
    web::{Data, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_500};
use common::db::Db;
use db_adapters::web_push_subscription::{WebPushSubscriptionMutation, WebPushSubscriptionQuery};
use entities::users_user;

use web_push_subscription::delete::delete_web_push_subscription;

#[tracing::instrument(skip(
    db, user
))]
#[delete("")]
pub async fn delete_web_push_subscription_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match delete_web_push_subscription(
                user.into_inner(),
                WebPushSubscriptionQuery::init_query(&db),
                WebPushSubscriptionMutation { db: &db.db },
            )
            .await
            {
                Ok(_) => HttpResponse::NoContent().finish(),
                Err(e) => response_500(e),
            }
        }
        None => response_401(),
    }
}
