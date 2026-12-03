use common::db::Db;
pub use domain_services::ticket::CreateTicketParams;
use domain_services::ticket::{TicketService, TicketServiceError, TicketServiceMutation};
use entities::users_user;
use thiserror::Error;

use crate::response_types::TicketVisible;

#[derive(Debug, Error)]
pub enum CreateTicketError {
    #[error("UserRelation not found")]
    UserRelationNotFound(),
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<TicketServiceError> for CreateTicketError {
    fn from(e: TicketServiceError) -> Self {
        match e {
            TicketServiceError::ValidationError(_) => Self::ValidationError(e.to_string()),
            TicketServiceError::UserRelationNotFound() => Self::UserRelationNotFound(),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.description.len = params.description.len(),
        params.is_special = params.is_special,
        params.is_draft = params.is_draft,
    ),
    skip_all
)]
pub async fn create_ticket(
    user: users_user::Model,
    params: CreateTicketParams,
    db: &Db,
) -> Result<TicketVisible, CreateTicketError> {
    let ticket_service = TicketService::init(db);

    let ticket = ticket_service.create_ticket(user.id, params).await?;

    Ok(TicketVisible::from(ticket))
}
