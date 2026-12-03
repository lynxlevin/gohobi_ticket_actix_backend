use base::errors::use_case_errors::UseCaseError;
use base::settings::types::Settings;
use common::db::encrypt_and_encode;
use db_adapters::web_push_subscription::{types::CreateWebPushSubscriptionParams, WebPushSubscriptionMutation};
use entities::users_user;
use serde::{Deserialize, Serialize};

use crate::response_types::WebPushSubscriptionVisible;

#[derive(Deserialize, Debug, Serialize, Clone, Default)]
pub struct WebPushSubscriptionCreateRequest {
    pub device_name: String,
    pub endpoint: String,
    pub expiration_epoch_time: Option<i64>,
    pub p256dh_key: String,
    pub auth_key: String,
}

pub async fn create_web_push_subscription<'a>(
    user: users_user::Model,
    settings: &Settings,
    params: WebPushSubscriptionCreateRequest,
    web_push_subscription_adapter: WebPushSubscriptionMutation<'a>,
) -> Result<WebPushSubscriptionVisible, UseCaseError> {
    let encrypted_endpoint =
        encrypt_and_encode(params.endpoint.clone(), settings).map_err(|_| UseCaseError::InternalServerError)?;
    let encrypted_p256dh_key =
        encrypt_and_encode(params.p256dh_key.clone(), settings).map_err(|_| UseCaseError::InternalServerError)?;
    let encrypted_auth_key =
        encrypt_and_encode(params.auth_key.clone(), settings).map_err(|_| UseCaseError::InternalServerError)?;
    web_push_subscription_adapter
        .upsert(CreateWebPushSubscriptionParams {
            user_id: user.id,
            device_name: params.device_name.clone(),
            endpoint: encrypted_endpoint,
            expiration_epoch_time: params.expiration_epoch_time,
            p256dh_key: encrypted_p256dh_key,
            auth_key: encrypted_auth_key,
        })
        .await
        .map(|subscription| WebPushSubscriptionVisible::from(subscription))
        .map_err(|_| UseCaseError::InternalServerError)
}
