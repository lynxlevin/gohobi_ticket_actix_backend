use chrono::NaiveDate;
use db_adapters::user_relation::UserRelationQuery;
use domain_services::ticket::{TicketService, TicketServiceError, TicketServiceQuery};
use entities::{user_relations_userrelation::UserRelationId, users_user::UserId};
use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CheckSpecialTicketAvailabilityError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<TicketServiceError> for CheckSpecialTicketAvailabilityError {
    fn from(e: TicketServiceError) -> Self {
        match e {
            _ => CheckSpecialTicketAvailabilityError::InternalServerError(e.to_string()),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpecialTicketAvailabilityQueryParam {
    pub year: i32,
    pub month: u32,
}
impl SpecialTicketAvailabilityQueryParam {
    pub fn validate(&self) -> Result<(), String> {
        self.validate_year()?;
        self.validate_month()?;
        Ok(())
    }

    fn validate_year(&self) -> Result<(), String> {
        if self.year > 2200 {
            return Err("Year must not be over 2200".to_string());
        }
        if self.year < 2000 {
            return Err("Year must not be under 2000".to_string());
        }
        Ok(())
    }

    fn validate_month(&self) -> Result<(), String> {
        if self.month < 1 || self.month > 12 {
            return Err("Month must be within 1 to 12".to_string());
        }

        Ok(())
    }
}

pub async fn check_special_ticket_availability(
    user_id: UserId,
    user_relation_id: UserRelationId,
    user_relation_query: UserRelationQuery<'_>,
    ticket_service: TicketService<'_>,
    query: SpecialTicketAvailabilityQueryParam,
) -> Result<bool, CheckSpecialTicketAvailabilityError> {
    user_relation_query
        .find_by_id(user_relation_id, user_id)
        .await
        .map_err(|e| CheckSpecialTicketAvailabilityError::InternalServerError(e.to_string()))?
        .ok_or(CheckSpecialTicketAvailabilityError::NotFound(format!(
            "UserRelation not found for id: {}.",
            user_relation_id
        )))?;

    let date = NaiveDate::from_ymd_opt(query.year, query.month, 1).ok_or(
        CheckSpecialTicketAvailabilityError::ValidationError("Invalid year or month.".to_string()),
    )?;

    let exists = ticket_service
        .check_special_ticket_existence(user_id, user_relation_id, date)
        .await?;

    Ok(!exists)
}
