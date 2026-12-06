use utoipa_actix_web::service_config::ServiceConfig;

mod active_event;
mod affiliations;
mod device_logs;
mod devices;
mod documentation;
mod events;
mod game_state;
#[path = "health_check.rs"]
mod health;
mod helpers;
mod players;
mod quickdraw;
mod quickdraw_reports;
mod score;
mod scoring;
mod teams;
mod version;

pub use active_event::write_in_active_event;
pub use device_logs::*;
pub use devices::*;
pub use documentation::configure_documentation;
pub use events::*;
pub use game_state::*;
pub use health::*;
pub use players::*;
pub use quickdraw::*;
pub use quickdraw_reports::*;
pub use score::*;
pub use scoring::*;
pub use teams::*;
pub use version::*;

pub use affiliations::*;

pub(crate) fn configure(config: &mut ServiceConfig) {
    health::configure(config);
    version::configure(config);
    devices::configure(config);
    device_logs::configure(config);
    players::configure(config);
    events::configure(config);
    game_state::configure(config);
    affiliations::configure(config);
    teams::configure(config);
    scoring::configure(config);
    quickdraw_reports::configure(config);
    quickdraw::configure(config);
    score::configure(config);
}
