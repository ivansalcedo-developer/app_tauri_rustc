mod model;
mod conexion;
mod commands;

use conexion::AppState;

#[cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    // Crear el estado de la app con BD inicializada
    let app_state = match AppState::new() {
        Ok(state) => state,
        Err(e) => {
            eprintln!("Error crítico al inicializar la BD: {}", e);
            std::process::exit(1);
        }
    };

    tauri::Builder
        ::default()
        .manage(app_state)
        .invoke_handler(
            tauri::generate_handler![
                commands::get_videos,
                commands::check_nginx_status
            ]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
