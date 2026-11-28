//! The Family Story app: a Tauri 2 shell around the Vue front end in `apps/app/src`.
//! The front end talks to the api over HTTP; the shell adds no commands or plugins yet
//! (camera, photo library, upload and notification plugins come with TASK-009).

/// Builds and runs the app. Desktop `main` and the mobile entry point both call this.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running the Family Story app");
}
