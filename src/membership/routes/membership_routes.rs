use crate::common::{MembershipState, Route};
use crate::membership::{create, delete, get_all, get_by_id, update};
use axum::{Router, routing::get};

pub struct MembershipRoutes;

impl Route for MembershipRoutes {
    type State = MembershipState;

    fn routes() -> Router<Self::State> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_by_id).patch(update).delete(delete))
    }
}
