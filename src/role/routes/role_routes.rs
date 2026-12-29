use crate::common::{RoleState, Route};
use crate::role::{create, delete, get_all, get_by_id, update};
use axum::{Router, routing::get};

pub struct RoleRoutes;

impl Route for RoleRoutes {
    type State = RoleState;

    fn routes() -> Router<Self::State> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_by_id).patch(update).delete(delete))
    }
}
