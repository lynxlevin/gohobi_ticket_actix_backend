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
