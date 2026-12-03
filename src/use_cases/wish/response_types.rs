use chrono::{DateTime, FixedOffset, NaiveDate};
use entities::{
    tickets_ticket::{self, TicketId},
    users_user::UserId,
    wish::{self, WishStatus},
    wish_reply,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use domain_services::web_push::WebPushResult;

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct WishVisible {
    pub id: Uuid,
    pub description: String,
    pub status: WishStatus,
    pub reactions: String,
    pub created_at: DateTime<FixedOffset>,
    pub ticket: TicketInner,
    pub has_replies: bool,
}
#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct TicketInner {
    pub id: TicketId,
    pub giving_user_id: UserId,
    pub description: String,
    pub gift_date: NaiveDate,
    pub is_special: bool,
}
impl From<(&wish::Model, &tickets_ticket::Model)> for WishVisible {
    fn from((wish, ticket): (&wish::Model, &tickets_ticket::Model)) -> Self {
        Self {
            id: wish.id,
            description: wish.description.to_owned(),
            reactions: wish.reactions.to_owned(),
            status: wish.status,
            created_at: wish.created_at,
            ticket: TicketInner {
                id: ticket.id,
                giving_user_id: ticket.giving_user_id,
                description: ticket.description.to_owned(),
                gift_date: ticket.gift_date,
                is_special: ticket.is_special,
            },
            has_replies: false,
        }
    }
}
impl WishVisible {
    pub fn has_replies(mut self, has_replies: bool) -> Self {
        self.has_replies = has_replies;
        self
    }
}

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct WishVisibleWithReplies {
    pub id: Uuid,
    pub description: String,
    pub reactions: String,
    pub status: WishStatus,
    pub created_at: DateTime<FixedOffset>,
    pub ticket: TicketInner,
    pub replies: Vec<WishReply>,
}
#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct WishReply {
    pub id: Uuid,
    pub description: String,
    pub reactions: String,
    pub posted_by_id: UserId,
    pub created_at: DateTime<FixedOffset>,
}
impl From<(&wish::Model, &tickets_ticket::Model)> for WishVisibleWithReplies {
    fn from((wish, ticket): (&wish::Model, &tickets_ticket::Model)) -> Self {
        Self {
            id: wish.id,
            description: wish.description.to_owned(),
            reactions: wish.reactions.to_owned(),
            status: wish.status,
            created_at: wish.created_at,
            ticket: TicketInner {
                id: ticket.id,
                giving_user_id: ticket.giving_user_id,
                description: ticket.description.to_owned(),
                gift_date: ticket.gift_date,
                is_special: ticket.is_special,
            },
            replies: vec![],
        }
    }
}
impl WishVisibleWithReplies {
    pub fn with_replies(mut self, replies: Vec<wish_reply::Model>) -> Self {
        self.replies = replies
            .iter()
            .map(|reply| WishReply {
                id: reply.id,
                description: reply.description.to_owned(),
                reactions: reply.reactions.to_owned(),
                posted_by_id: reply.posted_by_id,
                created_at: reply.created_at,
            })
            .collect();
        self
    }
}

#[derive(Deserialize, Serialize)]
pub struct ListWishesResponse {
    pub wishes: Vec<WishVisible>,
    pub page_count: Option<u64>,
}

#[derive(Deserialize, Serialize)]
pub struct WishReplyResponse {
    pub web_push_result: WebPushResult,
}
