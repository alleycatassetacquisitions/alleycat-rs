use crate::events::lock_active_event;
use actix_web::error;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// Hold the selected event through commit. A failed write rolls back.
/// With no active event, return HTTP 409 before running the write.
pub async fn write_in_active_event<T, E>(
    pool: &PgPool,
    write: impl AsyncFnOnce(&mut PgConnection, Uuid) -> Result<T, E>,
) -> Result<T, E>
where
    E: From<sqlx::Error> + From<actix_web::Error>,
{
    let mut transaction = pool.begin().await?;
    let event_id = lock_active_event(&mut transaction)
        .await?
        .ok_or_else(|| error::ErrorConflict("No active event"))?;
    let result = write(&mut transaction, event_id).await?;
    transaction.commit().await?;
    Ok(result)
}
