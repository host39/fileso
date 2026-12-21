//! Offers chosen folders of this computer to its owner's other devices. See `docs/devices.md`.

mod config;

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use fileso_core::{BoxError, Environment, FileService, UploadService};
use fileso_logger::LoggerOptions;
use fileso_storage::{LocalStore, UploadFiles};
use fileso_tunnel::agent::Agent;
use rustls::{ClientConfig, RootCertStore};

use crate::config::Config;

const PURGE_INTERVAL: Duration = Duration::from_secs(60 * 60);

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            #[expect(clippy::print_stderr, reason = "the logger may not be installed yet")]
            {
                eprintln!("{error}");
            }
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), BoxError> {
    let config = Config::parse(&std::env::vars().collect())?;
    fileso_logger::init(LoggerOptions {
        environment: Environment::Production,
        level: config.log_level,
    })?;
    std::fs::create_dir_all(&config.state_dir)?;

    let store = Arc::new(LocalStore::new(config.shares.folders));
    for share in store.unavailable() {
        tracing::warn!(share = %share, "device.shares.unavailable");
    }
    let files = Arc::new(FileService::new(config.shares.shares, store.clone()));
    let repository = Arc::new(UploadFiles::new(config.state_dir));
    let uploads = Arc::new(UploadService::new(files.clone(), store, repository));
    let agent = Agent {
        server: config.server,
        key: config.key,
        tls: Arc::new(tls()?),
        files,
        uploads: uploads.clone(),
    };
    tokio::select! {
        () = agent.run() => {}
        () = purge(&uploads) => {}
        () = stopped() => tracing::info!("device.stopped"),
    }
    Ok(())
}

/// Trusts what the system trusts, so a server with a certificate of the owner's own CA works.
fn tls() -> Result<ClientConfig, BoxError> {
    let found = rustls_native_certs::load_native_certs();
    for error in &found.errors {
        tracing::warn!(error = %error, "device.certificates.unreadable");
    }
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(found.certs);
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    Ok(ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

async fn purge(uploads: &UploadService) {
    let mut hourly = tokio::time::interval(PURGE_INTERVAL);
    loop {
        hourly.tick().await;
        if let Err(error) = uploads.purge().await {
            tracing::warn!(error = %error, "device.purge.failed");
        }
    }
}

/// Resolves on Ctrl+C or SIGTERM. An upload that is running continues after the next start.
async fn stopped() {
    #[cfg(unix)]
    if let Ok(mut terminate) =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
    {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}
