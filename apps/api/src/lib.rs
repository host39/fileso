//! HTTP adapter: builds the axum app from its dependencies.
//!
//! The server gets its dependencies from [`helpers::bootstrap::ApiContext::create`].
//! Route handlers never wire services themselves.

pub mod config;
pub mod helpers;
pub mod routes;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::middleware::{from_fn, from_fn_with_state};
use fileso_core::{DeviceService, FileService, UploadService};
use fileso_database::DbPool;
use fileso_middleware::{
    CorsOptions, Gate, Tickets, basic_auth, catch_panics, cors, method_not_allowed, not_found,
    request_id, request_logger, security_headers,
};
use fileso_routes::FilesState;
use fileso_storage::Shares;
use fileso_tunnel::Hub;
use rsauth::RsAuth;

pub use crate::config::{AppConfig, AppState};

pub struct AppDependencies {
    pub config: AppConfig,
    pub db: DbPool,
    pub auth: RsAuth,
    pub shares: Shares,
    pub files: Arc<FileService>,
    pub uploads: Arc<UploadService>,
    pub devices: Arc<DeviceService>,
}

pub fn create_app(dependencies: AppDependencies) -> Router {
    let AppDependencies {
        config,
        db,
        auth,
        shares,
        files,
        uploads,
        devices,
    } = dependencies;

    let cors_options = CorsOptions {
        allow_localhost: config.environment.is_local(),
        allowed_origins: config.cors_allowed_origins.clone(),
    };
    let web = config.web_dir.as_deref().map(routes::web::files);
    let tickets = Tickets::default();
    let gate = Gate::new(
        auth.clone(),
        Arc::clone(&files),
        tickets.clone(),
        config.public_hosts.clone(),
    );
    let state = AppState {
        config: Arc::new(config),
        db,
        shares: Arc::new(shares),
        devices,
        hub: Hub::default(),
        tickets,
    };
    let files = FilesState {
        files,
        uploads,
        api: "/api".into(),
        dav: "/dav".into(),
    };

    let dav = fileso_routes::dav::router(files.clone())
        .merge(routes::devices::dav())
        .layer(from_fn_with_state(gate.clone(), fileso_middleware::gate))
        .layer(from_fn(basic_auth));
    let (router, openapi) = routes::router(&auth, gate, files).split_for_parts();
    let router = router.method_not_allowed_fallback(method_not_allowed);
    let router = match web {
        Some(files) => {
            router.fallback(move |request: Request| routes::web::serve(files.clone(), request))
        }
        None => router.fallback(not_found),
    };
    #[cfg(feature = "docs")]
    let router = if state.config.environment.is_local() {
        router.merge(routes::docs::router(openapi))
    } else {
        router
    };
    #[cfg(not(feature = "docs"))]
    drop(openapi);

    // `layer` wraps everything added before it, so the last layer is the outermost.
    router
        .layer(cors(cors_options))
        // After `cors`, which answers every `OPTIONS` request itself: file managers ask with it
        // what the server can do.
        .merge(dav)
        .layer(catch_panics())
        .layer(from_fn(request_logger))
        .layer(from_fn(request_id))
        .layer(from_fn(security_headers))
        .with_state(state)
}
