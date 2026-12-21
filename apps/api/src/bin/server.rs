//! HTTP server, with one-shot commands to create its secrets and to migrate.

use std::path::Path;
use std::process::ExitCode;

use fileso_api::helpers::bootstrap::ApiContext;
use fileso_api::helpers::serve::{Limits, serve as serve_app};
use fileso_api::helpers::setup::add_secrets;
use fileso_core::BoxError;
use fileso_database::operations::migrate;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<ExitCode, BoxError> {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, _) => Ok(run().await),
        (Some(command), None) if command == "migrate" => Ok(migrate::execute().await),
        (Some(command), Some(file)) if command == "setup" => Ok(set_up(Path::new(&file))),
        _ => Err("usage: server [migrate | setup <environment file>]".into()),
    }
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command that answers the operator at the terminal"
)]
fn set_up(file: &Path) -> ExitCode {
    match add_secrets(file) {
        Ok(added) if added.is_empty() => println!("Nothing to add to {}", file.display()),
        Ok(added) => println!("Added {} to {}", added.join(", "), file.display()),
        Err(error) => {
            eprintln!("api.setup.failed {}: {error}", file.display());
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

async fn run() -> ExitCode {
    let context = match ApiContext::create().await {
        Ok(context) => context,
        Err(error) => {
            #[expect(
                clippy::print_stderr,
                reason = "the logger is not installed yet, so stderr is the only output"
            )]
            {
                eprintln!("api.server.start.failed {error}");
            }
            return ExitCode::FAILURE;
        }
    };

    match serve(context).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error = %error, "api.server.failed");
            ExitCode::FAILURE
        }
    }
}

async fn serve(context: ApiContext) -> Result<(), BoxError> {
    let ApiContext { config, app, db } = context;
    let listener = TcpListener::bind((config.host.as_str(), config.port)).await?;
    tracing::info!(
        host = config.host,
        port = config.port,
        environment = %config.environment,
        "api.server.listening"
    );

    serve_app(listener, app, Limits::default(), shutdown()).await?;

    db.close().await;
    tracing::info!("api.server.stopped");
    Ok(())
}

/// Resolves on Ctrl+C or SIGTERM so in-flight requests can finish.
async fn shutdown() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(error = %error, "api.server.signal.unavailable");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => tracing::info!(signal = "SIGINT", "api.server.shutdown"),
        () = terminate => tracing::info!(signal = "SIGTERM", "api.server.shutdown"),
    }
}
