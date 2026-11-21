use actix_web::web::{scope, ServiceConfig};

pub fn diary_routes(cfg: &mut ServiceConfig) {
    cfg.service(
        scope("/diaries")
            .service(crate::diary::create::create_diary_endpoint)
            .service(crate::diary::list::list_diary_endpoint)
            .service(crate::diary::update::update_diary_endpoint)
            .service(crate::diary::mark_read::mark_diary_read_endpoint),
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
