pub mod handler;
pub mod model;
pub mod repo;
pub mod routes;
pub mod service;

pub use crate::common::ServiceError;
pub use handler::role_permission_handler::{create, delete, get, get_all, update};
pub use model::role_permission_model::{
    RolePermissionDTO, RolePermissionDTOCreate, RolePermissionDTOUpdate, RolePermissionModel,
};
pub use repo::role_permission_repo::RolePermissionRepo;
pub use routes::role_permission_routes::RolePermissionRoutes;
pub use service::role_permission_service::RolePermissionService;
