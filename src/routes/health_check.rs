use actix_web::HttpResponse;
use actix_web::get;
use utoipa_actix_web::service_config::ServiceConfig;

pub(super) fn configure(config: &mut ServiceConfig) {
    config.service(health_check);
}

#[utoipa::path(
    tag = "System", summary = "Check server availability",
    responses((status = 200, description = "Server is running; empty body. This does not check database health."))
)]
#[get("/health_check")]
pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().finish()
}
