use std::sync::Arc;

use fileso_core::DeviceService;
use fileso_database::DbPool;
use fileso_middleware::Tickets;
use fileso_storage::Shares;
use fileso_tunnel::Hub;

use crate::config::AppConfig;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: DbPool,
    pub shares: Arc<Shares>,
    pub devices: Arc<DeviceService>,
    pub hub: Hub,
    pub tickets: Tickets,
}
