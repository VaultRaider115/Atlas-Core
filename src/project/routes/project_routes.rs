use crate::common::{ProjectState, Route};
use crate::project::{create, delete, get_all, get_by_id, update};
use axum::{Router, routing::get};

pub struct ProjectRoutes;

impl Route for ProjectRoutes {
    type State = ProjectState;

    fn routes() -> Router<Self::State> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_by_id).patch(update).delete(delete))
    }
}
