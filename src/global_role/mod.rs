pub mod handler;
pub mod model;
pub mod repo;
pub mod routes;
pub mod service;

pub use crate::common::ServiceError;
pub use handler::global_role_handler::{create, delete, get_all, get_by_id, update};
pub use model::global_role_model::{
    GlobalRoleDTO, GlobalRoleDTOCreate, GlobalRoleDTOUpdate, GlobalRoleModel,
};
pub use repo::global_role_repo::GlobalRoleRepo;
pub use routes::global_role_routes::GlobalRoleRoutes;
pub use service::global_role_service::GlobalRoleService;
