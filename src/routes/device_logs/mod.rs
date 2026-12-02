mod get;
mod write;

pub use get::*;
pub use write::*;

use utoipa_actix_web::service_config::ServiceConfig;

pub(super) fn configure(config: &mut ServiceConfig) {
    config.service(get_device_logs).service(write_device_log);
}
