mod common;
mod config;
mod global_role;
mod health;
mod membership;
mod organization;
mod permission;
mod project;
mod role;
mod role_permission;
mod security;
mod task;
mod user;

use axum::Router;
use config::{create_pool, from_env};
use std::sync::Arc;
use tokio::{net::TcpListener, runtime};

use crate::{
    common::{
        GlobalRoleState, MembershipState, OrgState, PermissionState, ProjectState, Repo,
        RolePermissionState, RoleState, Route, Service, TaskState, UserState, require_session,
    },
    global_role::{GlobalRoleRepo, GlobalRoleRoutes, GlobalRoleService},
    health::health_route,
    membership::{MembershipRepo, MembershipRoutes, MembershipService},
    organization::{OrgRepo, OrgRoutes, OrgService},
    permission::{PermissionRepo, PermissionRoutes, PermissionService},
    project::{ProjectRepo, ProjectRoutes, ProjectService},
    role::{RoleRepo, RoleRoutes, RoleService},
    role_permission::{RolePermissionRepo, RolePermissionRoutes, RolePermissionService},
    security::{aes::AES_KEY, hmac::HMAC_KEY, jwt::JWT_KEY},
    task::{TaskRepo, TaskRoutes, TaskService},
    user::{UserRepo, UserRoutes, UserService},
};

#[derive(Debug, thiserror::Error)]
pub enum AppErr {
    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error(transparent)]
    ConfigErr(#[from] config::config_mod::ConfigError),

    #[error(transparent)]
    DatabaseError(#[from] sqlx::Error),
}

fn main() -> Result<(), AppErr> {
    tracing_subscriber::fmt::init();

    let _ = &*HMAC_KEY;
    let _ = &*AES_KEY;
    let _ = &*JWT_KEY;

    let conf = from_env()?;

    let runtime = runtime::Builder::new_multi_thread().enable_all().build()?;

    let repo = Arc::new(Repo::new(runtime.block_on(create_pool(&conf))?));

    let service_user = UserService::new(Service::new(UserRepo::new(repo.clone())));
    let service_org = OrgService::new(Service::new(OrgRepo::new(repo.clone())));
    let service_membership =
        MembershipService::new(Service::new(MembershipRepo::new(repo.clone())));
    let service_global_role =
        GlobalRoleService::new(Service::new(GlobalRoleRepo::new(repo.clone())));
    let service_role = RoleService::new(Service::new(RoleRepo::new(repo.clone())));
    let service_permission =
        PermissionService::new(Service::new(PermissionRepo::new(repo.clone())));
    let service_role_permission =
        RolePermissionService::new(Service::new(RolePermissionRepo::new(repo.clone())));
    let service_project = ProjectService::new(Service::new(ProjectRepo::new(repo.clone())));
    let service_task = TaskService::new(Service::new(TaskRepo::new(repo.clone())));

    let user_router = UserRoutes::routes().with_state(UserState {
        service: Arc::new(service_user),
    });
    let org_router = OrgRoutes::routes().with_state(OrgState {
        service: Arc::new(service_org),
    });
    let membership_router = MembershipRoutes::routes().with_state(MembershipState {
        service: Arc::new(service_membership),
    });
    let global_role_router = GlobalRoleRoutes::routes().with_state(GlobalRoleState {
        service: Arc::new(service_global_role),
    });
    let role_router = RoleRoutes::routes().with_state(RoleState {
        service: Arc::new(service_role),
    });
    let permission_router = PermissionRoutes::routes().with_state(PermissionState {
        service: Arc::new(service_permission),
    });
    let role_permission_router = RolePermissionRoutes::routes().with_state(RolePermissionState {
        service: Arc::new(service_role_permission),
    });
    let project_router = ProjectRoutes::routes().with_state(ProjectState {
        service: Arc::new(service_project),
    });
    let task_router = TaskRoutes::routes().with_state(TaskState {
        service: Arc::new(service_task),
    });

    runtime.block_on(async move {
        let listen = TcpListener::bind("0.0.0.0:8080").await?;
        let admin_router = Router::new()
            .nest("/api/user", user_router)
            .nest("/api/global-role", global_role_router)
            .nest("/api/organization", org_router)
            .nest("/api/membership", membership_router)
            .nest("/api/role", role_router)
            .nest("/api/permission", permission_router)
            .nest("/api/role-permission", role_permission_router)
            .nest("/api/project", project_router)
            .nest("/api/task", task_router)
            .layer(axum::middleware::from_fn_with_state(
                repo.clone(),
                require_session,
            ));

        let route = Router::new().merge(health_route()).merge(admin_router);

        axum::serve(listen, route).await?;
        Ok::<(), std::io::Error>(())
    })?;

    Ok(())
}
