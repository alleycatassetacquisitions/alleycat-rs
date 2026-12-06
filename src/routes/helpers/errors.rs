use actix_web::error;

/// Route handlers can use `?` for both SQLx and Actix errors.
pub(in crate::routes) type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug)]
pub(in crate::routes) enum ApiError {
    Database(sqlx::Error),
    Http(actix_web::Error),
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl From<actix_web::Error> for ApiError {
    fn from(error: actix_web::Error) -> Self {
        Self::Http(error)
    }
}

impl ApiError {
    pub(in crate::routes) fn with_database_message(
        self,
        message: &'static str,
    ) -> actix_web::Error {
        match self {
            Self::Database(error) => database_error(error, message),
            Self::Http(error) => error,
        }
    }
}

impl From<ApiError> for actix_web::Error {
    fn from(error: ApiError) -> Self {
        error.with_database_message("Database operation failed")
    }
}

// Handle only unexpected database failures here. Expected conflicts and missing
// resources belong to the route. Messages must be fixed, safe client-facing text.
pub(in crate::routes) fn database_error(
    error: sqlx::Error,
    message: &'static str,
) -> actix_web::Error {
    // Log the details in the current request span, never in the response.
    tracing::error!(?error, "{message}");
    error::ErrorInternalServerError(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, HttpResponse, test, web};

    #[actix_web::test]
    async fn database_failure_uses_the_default_public_message() {
        async fn handler() -> ApiResult<HttpResponse> {
            Err(sqlx::Error::PoolClosed)?
        }

        let app = test::init_service(App::new().default_service(web::to(handler))).await;
        let response = test::call_service(&app, test::TestRequest::get().to_request()).await;
        assert_eq!(response.status(), 500);
        assert_eq!(test::read_body(response).await, "Database operation failed");
    }
}
