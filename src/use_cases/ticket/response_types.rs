use chrono::{DateTime, FixedOffset, NaiveDate};
use entities::{
    tickets_ticket::{self, TicketId, TicketStatus},
    user_relations_userrelation::UserRelationId,
    users_user::UserId,
    wish::{self, WishStatus},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use domain_services::web_push::WebPushResult;

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct ListTicketResponse {
    pub tickets: Vec<TicketVisible>,
}

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct TicketVisible {
    pub id: TicketId,
    pub user_relation_id: UserRelationId,
    pub giving_user_id: UserId,
    pub description: String,
    pub gift_date: NaiveDate,
    pub status: TicketStatus,
    pub is_special: bool,
    pub wish: Option<WishInner>,
}

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct WishInner {
    pub id: Uuid,
    pub description: String,
    pub status: WishStatus,
    pub created_at: DateTime<FixedOffset>,
}

impl From<tickets_ticket::Model> for TicketVisible {
    fn from(value: tickets_ticket::Model) -> Self {
        Self {
            id: value.id,
            user_relation_id: value.user_relation_id,
            giving_user_id: value.giving_user_id,
            description: value.description,
            gift_date: value.gift_date,
            status: value.status,
            is_special: value.is_special,
            wish: None,
        }
    }
}
impl From<&tickets_ticket::Model> for TicketVisible {
    fn from(value: &tickets_ticket::Model) -> Self {
        Self {
            id: value.id,
            user_relation_id: value.user_relation_id,
            giving_user_id: value.giving_user_id,
            description: value.description.to_owned(),
            gift_date: value.gift_date,
            status: value.status,
            is_special: value.is_special,
            wish: None,
        }
    }
}
impl TicketVisible {
    pub fn with_wish(mut self, wish: &wish::Model) -> Self {
        self.wish = Some(WishInner {
            id: wish.id,
            description: wish.description.clone(),
            status: wish.status,
            created_at: wish.created_at,
        });
        self
    }
}

#[derive(Deserialize, Debug, Serialize)]
pub struct UpsertTicketResponse {
    pub ticket: TicketVisible,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct MakeWishResponse {
    pub ticket: TicketVisible,
    pub web_push_result: WebPushResult,
}
