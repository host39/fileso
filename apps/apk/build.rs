fn main() {
    // Names the commands, so that `capabilities/default.json` has to allow each one.
    let commands = &[
        "allow_network",
        "connect",
        "leave",
        "open_access_settings",
        "open_file",
        "share_files",
    ];
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(commands)),
    )
    .expect("the Tauri build script runs");
}
