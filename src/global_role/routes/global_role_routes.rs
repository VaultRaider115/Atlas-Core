use crate::common::{GlobalRoleState, Route};
use crate::global_role::{create, delete, get_all, get_by_id, update};
use axum::{Router, routing::get};

pub struct GlobalRoleRoutes;

impl Route for GlobalRoleRoutes {
    type State = GlobalRoleState;

    fn routes() -> Router<Self::State> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_by_id).patch(update).delete(delete))
    }
}
