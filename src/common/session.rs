use crate::common::Repo;
use crate::security::verify_token;
use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sqlx::{Postgres, Transaction};
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};
use uuid::Uuid;

const ORGANIZATION_ID_HEADER: &str = "x-atlas-organization-id";

tokio::task_local! {
    static CURRENT_TX: Arc<Mutex<Option<Transaction<'static, Postgres>>>>;
}

#[derive(Debug, Clone, Default)]
pub struct SessionContext {
    pub user_id: Option<Uuid>,
    pub organization_id: Option<Uuid>,
    pub is_superadmin: bool,
}

impl SessionContext {
    fn from_headers(headers: &HeaderMap) -> Result<Self, StatusCode> {
        let token = bearer_token(headers).ok_or(StatusCode::UNAUTHORIZED)?;
        let claims = verify_token(token).map_err(|_| StatusCode::UNAUTHORIZED)?;

        let is_superadmin = matches!(claims.global_role.as_str(), "superadmin" | "admin");
        if !is_superadmin {
            return Err(StatusCode::FORBIDDEN);
        }

        let organization_id = match headers.get(ORGANIZATION_ID_HEADER) {
            Some(value) => {
                let value = value.to_str().map_err(|_| StatusCode::BAD_REQUEST)?.trim();
                if value.is_empty() {
                    None
                } else {
                    Some(Uuid::parse_str(value).map_err(|_| StatusCode::BAD_REQUEST)?)
                }
            }
            None => None,
        };

        Ok(SessionContext {
            user_id: Some(claims.user_id),
            organization_id,
            is_superadmin,
        })
    }
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let mut parts = value.split_whitespace();
    let scheme = parts.next()?;
    let token = parts.next()?;
    if parts.next().is_some() || !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    Some(token)
}

async fn set_session_context(
    tx: &mut Transaction<'static, Postgres>,
    context: &SessionContext,
) -> Result<(), sqlx::Error> {
    let user_id = context.user_id.map(|id| id.to_string()).unwrap_or_default();
    let organization_id = context
        .organization_id
        .map(|id| id.to_string())
        .unwrap_or_default();

    for (key, value) in [
        ("app.current_user_id", user_id.as_str()),
        ("app.current_organization_id", organization_id.as_str()),
        (
            "app.is_superadmin",
            if context.is_superadmin { "true" } else { "false" },
        ),
    ] {
        sqlx::query("SELECT set_config($1, $2, true)")
            .bind(key)
            .bind(value)
            .execute(&mut **tx)
            .await?;
    }

    Ok(())
}

pub async fn require_session(
    State(repo): State<Arc<Repo>>,
    request: Request,
    next: Next,
) -> Response {
    let context = match SessionContext::from_headers(request.headers()) {
        Ok(context) => context,
        Err(status) => return status.into_response(),
    };

    let mut tx = match repo.get_pool().begin().await {
        Ok(tx) => tx,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    if set_session_context(&mut tx, &context).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let tx_slot = Arc::new(Mutex::new(Some(tx)));
    let response = CURRENT_TX
        .scope(Arc::clone(&tx_slot), next.run(request))
        .await;

    let tx = tx_slot.lock().await.take();
    if let Some(tx) = tx {
        if response.status().is_success() {
            if tx.commit().await.is_err() {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        } else if tx.rollback().await.is_err() {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    }

    response
}

pub async fn lock_current_tx(
) -> OwnedMutexGuard<Option<Transaction<'static, Postgres>>> {
    let tx = CURRENT_TX
        .try_with(Arc::clone)
        .expect("No hay una transacción de sesión activa");
    tx.lock_owned().await
}
