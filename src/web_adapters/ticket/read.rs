use actix_web::{
    put,
    web::{Data, Path, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_401, response_403, response_404, response_500};
use common::db::Db;
use domain_services::ticket::TicketService;
use entities::{tickets_ticket::TicketId, users_user};
use serde::{Deserialize, Serialize};

use ticket::{
    read::{read_ticket, ReadTicketError},
    response_types::UpsertTicketResponse,
};

#[derive(Deserialize, Serialize, Debug)]
struct PathParam {
    ticket_id: TicketId,
}

#[put("/{ticket_id}/read/")]
async fn read_ticket_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match read_ticket(
                user.into_inner(),
                path_param.into_inner().ticket_id,
                TicketService::init(&db),
            )
            .await
            {
                Ok(ticket) => HttpResponse::Ok().json(UpsertTicketResponse { ticket }),
                Err(e) => match e {
                    ReadTicketError::Forbidden(message) => response_403(&message),
                    ReadTicketError::NotFound(message) => response_404(&message),
                    ReadTicketError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
