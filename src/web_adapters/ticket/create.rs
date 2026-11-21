use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_400, response_401, response_404, response_500};
use chrono::NaiveDate;
use common::db::Db;
use entities::{user_relations_userrelation::UserRelationId, users_user};

use serde::{Deserialize, Serialize};
use ticket::{
    create::{create_ticket, CreateTicketError, CreateTicketParams as UseCaseParam},
    response_types::UpsertTicketResponse,
};

#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct CreateTicketParams {
    pub gift_date: NaiveDate,
    pub description: String,
    pub user_relation_id: UserRelationId,
    pub is_special: bool,
    pub is_draft: bool,
}
#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct CreateTicketRequest {
    pub ticket: CreateTicketParams,
}
impl Into<UseCaseParam> for CreateTicketParams {
    fn into(self) -> UseCaseParam {
        UseCaseParam {
            gift_date: self.gift_date,
            description: self.description,
            user_relation_id: self.user_relation_id,
            is_special: self.is_special,
            is_draft: self.is_draft,
        }
    }
}

#[post("/")]
async fn create_ticket_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    params: Json<CreateTicketRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match create_ticket(user.into_inner(), params.into_inner().ticket.into(), &db).await {
            Ok(ticket) => HttpResponse::Created().json(UpsertTicketResponse { ticket }),
            Err(e) => match e {
                CreateTicketError::ValidationError(e) => response_400(&e.to_string()),
                CreateTicketError::UserRelationNotFound() => response_404(e),
                CreateTicketError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
