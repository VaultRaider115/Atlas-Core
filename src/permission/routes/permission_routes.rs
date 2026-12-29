use crate::common::{PermissionState, Route};
use crate::permission::{create, delete, get_all, get_by_id, update};
use axum::{Router, routing::get};

pub struct PermissionRoutes;

impl Route for PermissionRoutes {
    type State = PermissionState;

    fn routes() -> Router<Self::State> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_by_id).patch(update).delete(delete))
    }
}
