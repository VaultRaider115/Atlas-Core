use crate::global_role::GlobalRoleService;
use crate::membership::MembershipService;
use crate::organization::OrgService;
use crate::permission::PermissionService;
use crate::project::ProjectService;
use crate::role::RoleService;
use crate::role_permission::RolePermissionService;
use crate::task::TaskService;
use crate::user::UserService;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct UserState {
    pub service: Arc<UserService>,
}

#[derive(Debug, Clone)]
pub struct OrgState {
    pub service: Arc<OrgService>,
}

#[derive(Debug, Clone)]
pub struct MembershipState {
    pub service: Arc<MembershipService>,
}

#[derive(Debug, Clone)]
pub struct GlobalRoleState {
    pub service: Arc<GlobalRoleService>,
}

#[derive(Debug, Clone)]
pub struct RoleState {
    pub service: Arc<RoleService>,
}

#[derive(Debug, Clone)]
pub struct PermissionState {
    pub service: Arc<PermissionService>,
}

#[derive(Debug, Clone)]
pub struct RolePermissionState {
    pub service: Arc<RolePermissionService>,
}

#[derive(Debug, Clone)]
pub struct ProjectState {
    pub service: Arc<ProjectService>,
}

#[derive(Debug, Clone)]
pub struct TaskState {
    pub service: Arc<TaskService>,
}
