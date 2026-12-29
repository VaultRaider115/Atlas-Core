use crate::common::{RolePermissionState, Route};
use crate::role_permission::{create, delete, get as get_role_permission, get_all, update};
use axum::{Router, routing::get};

pub struct RolePermissionRoutes;

impl Route for RolePermissionRoutes {
    type State = RolePermissionState;

    fn routes() -> Router<Self::State> {
        Router::new().route("/", get(get_all).post(create)).route(
            "/{role_id}/{permission_id}",
            get(get_role_permission).patch(update).delete(delete),
        )
    }
}
