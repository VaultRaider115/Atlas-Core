use crate::common::{Route, TaskState};
use crate::task::{create, delete, get_all, get_by_id, update};
use axum::{Router, routing::get};

pub struct TaskRoutes;

impl Route for TaskRoutes {
    type State = TaskState;

    fn routes() -> Router<Self::State> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_by_id).patch(update).delete(delete))
    }
}
