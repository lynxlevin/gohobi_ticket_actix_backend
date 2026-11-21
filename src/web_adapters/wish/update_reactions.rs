use actix_web::{
    put,
    web::{Data, Json, Path, ReqData},
    HttpResponse,
};
use base::errors::error_responses::{response_400, response_401, response_404, response_500};
use common::db::Db;
use entities::users_user;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use wish::update_reactions::{
    update_wish_reactions, UpdateWishReactionRequest as UseCaseParam, WishUpdateReactionsError,
};

#[derive(Deserialize, Serialize, Debug)]
struct PathParam {
    wish_id: Uuid,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct UpdateWishReactionRequest {
    pub reactions: String,
}
impl Into<UseCaseParam> for UpdateWishReactionRequest {
    fn into(self) -> UseCaseParam {
        UseCaseParam { reactions: self.reactions }
    }
}

#[put("/{wish_id}/reactions/")]
async fn update_wish_reactions_endpoint(
    db: Data<Db>,
    user: Option<ReqData<users_user::Model>>,
    path_param: Path<PathParam>,
    params: Json<UpdateWishReactionRequest>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match update_wish_reactions(user.into_inner(), path_param.wish_id, params.into_inner().into(), &db)
                .await
            {
                Ok(wish) => HttpResponse::Ok().json(wish),
                Err(e) => match e {
                    WishUpdateReactionsError::NotWishReceiver() => response_400(&e.to_string()),
                    WishUpdateReactionsError::WishNotFound() => response_404(e.to_string()),
                    WishUpdateReactionsError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
