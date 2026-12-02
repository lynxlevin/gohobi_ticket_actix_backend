use chrono::NaiveDate;
pub use diary::response_types::{DiaryTag, DiaryVisible};
use entities::user_relations_userrelation::UserRelationId;
use serde::{Deserialize, Serialize};
use ticket::response_types::TicketVisible;

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct ListUserRelationsResponse {
    pub user_relations: Vec<UserRelationVisible>,
}

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct UserRelationVisible {
    pub id: UserRelationId,
    pub related_username: String,
    pub giving_ticket_img: Option<String>,
    pub receiving_ticket_img: Option<String>,
    pub first_giving_ticket_date: Option<NaiveDate>,
    pub first_receiving_ticket_date: Option<NaiveDate>,
    pub first_diary_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize)]
pub struct SearchResponse {
    pub giving_tickets: Vec<TicketVisible>,
    pub receiving_tickets: Vec<TicketVisible>,
    pub diaries: Vec<DiaryVisible>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct AvailableTicketsResponse {
    pub oldest: AvailableTicketsOldest,
}
#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct AvailableTicketsOldest {
    pub normal: Option<TicketVisible>,
    pub special: Option<TicketVisible>,
}
