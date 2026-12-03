use actix_web::{http, test, HttpMessage};
use sea_orm::{ActiveModelTrait, DbErr};
use serde::{Deserialize, Serialize};

use crate::utils::{init_app, Connections};
use test_helpers::factory::{self, WebPushSubscriptionFactory};

const URI: &str = "/api/web_push_subscription";

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct Response {
    pub device_name: String,
    pub expiration_epoch_time: Option<i64>,
}

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, settings } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let subscription = factory::web_push_subscription(user.id)
        .encrypt_and_encode_sensitive_fields(&settings)
        .insert(&db.db)
        .await?;

    let req = test::TestRequest::get().uri(URI).to_request();
    req.extensions_mut().insert(user.clone());

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::OK);

    let body: Option<Response> = test::read_body_json(resp).await;
    let expected = Some(Response {
        device_name: subscription.device_name.clone(),
        expiration_epoch_time: subscription.expiration_epoch_time,
    });

    assert_eq!(body, expected);

    Ok(())
}

#[actix_web::test]
async fn happy_path_no_subscription() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;

    let req = test::TestRequest::get().uri(URI).to_request();
    req.extensions_mut().insert(user.clone());

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::OK);

    let body: Option<Response> = test::read_body_json(resp).await;

    assert_eq!(body, None);

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, .. } = init_app().await?;

    let req = test::TestRequest::get().uri(URI).to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
