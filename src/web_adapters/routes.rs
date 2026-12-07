use actix_web::web::{scope, ServiceConfig};

pub fn auth_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/users")
            .service(user::login::login_user_endpoint)
            .service(user::get_me::get_me_endpoint)
            .service(user::logout::logout_endpoint),
    );
}

pub fn user_relation_routes(cfg: &mut ServiceConfig) {
    cfg.service(crate::user_relation::list::list_user_relations_endpoint)
        .service(crate::user_relation::special_ticket_availability::special_ticket_availability_endpoint)
        .service(crate::user_relation::search::search_endpoint)
        .service(crate::user_relation::available_tickets::available_tickets_endpoint);
}

pub fn diary_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/diaries")
            .service(crate::diary::create::create_diary_endpoint)
            .service(crate::diary::list::list_diary_endpoint)
            .service(crate::diary::update::update_diary_endpoint)
            .service(crate::diary::mark_read::mark_diary_read_endpoint)
            .service(crate::diary::delete::delete_diary_endpoint),
    );
}

pub fn diary_tag_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/diary_tags")
            .service(crate::diary_tag::list::list_diary_tags_endpoint)
            .service(crate::diary_tag::get::get_diary_tag_endpoint)
            .service(crate::diary_tag::bulk_update::bulk_update_diary_tags_endpoint)
            .service(crate::diary_tag::delete::delete_diary_tag_endpoint),
    );
}

pub fn ticket_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/tickets")
            .service(crate::ticket::list::list_tickets_endpoint)
            .service(crate::ticket::create::create_ticket_endpoint)
            .service(crate::ticket::update::update_ticket_endpoint)
            .service(crate::ticket::read::read_ticket_endpoint)
            .service(crate::ticket::make_wish::make_wish_endpoint)
            .service(crate::ticket::delete::delete_ticket_endpoint),
    );
}

pub fn wish_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/{user_relation_id}/wish")
            .service(crate::wish::list::list_wishes_endpoint)
            .service(crate::wish::get::get_wish_endpoint)
            .service(crate::wish::update_reactions::update_wish_reactions_endpoint)
            .service(crate::wish::reply::wish_reply_endpoint),
    );
}

pub fn wish_reply_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/{user_relation_id}/wish_replies")
            .service(crate::wish_reply::update_reactions::update_wish_reply_reactions_endpoint),
    );
}

pub fn web_push_subscription_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/web_push_subscription")
            .service(crate::web_push_subscription::create::create_web_push_subscription_endpoint)
            .service(crate::web_push_subscription::delete::delete_web_push_subscription_endpoint)
            .service(crate::web_push_subscription::list::list_web_push_subscription_endpoint)
            .service(crate::web_push_subscription::send_web_push::send_web_push_endpoint),
    );
}
