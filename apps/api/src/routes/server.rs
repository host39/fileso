//! What the web app tells about the server itself. The operator's files decide it, so there is
//! nothing to change here.

use axum::Json;
use axum::extract::State;
use fileso_contracts::{DetailsResponse, ServerDto, ServerShareDto};
use fileso_core::{Caller, UploadService};
use fileso_middleware::FileCaller;
use fileso_routes::files::share_access;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(details))
}

#[utoipa::path(
    get,
    path = "/server",
    tag = "files",
    responses(
        (status = OK, description = "The server. Only the owner sees how its shares are set up", body = DetailsResponse<ServerDto>)
    )
)]
async fn details(
    State(state): State<AppState>,
    FileCaller(caller): FileCaller,
) -> Json<DetailsResponse<ServerDto>> {
    let shares = match caller {
        Caller::Owner => state.shares.shares.as_slice(),
        Caller::Network(_) => &[],
    };
    let describe = |share: &fileso_core::Share| ServerShareDto {
        name: share.name.to_string(),
        access: share_access(share.access),
        folder: state
            .shares
            .folders
            .get(&share.name)
            .map(|folder| folder.display().to_string())
            .unwrap_or_default(),
        networks: share.networks.iter().map(ToString::to_string).collect(),
    };
    Json(DetailsResponse {
        data: ServerDto {
            name: state.config.server_name.clone(),
            uploads_kept_days: UploadService::KEPT_DAYS,
            shares: shares.iter().map(describe).collect(),
        },
    })
}
