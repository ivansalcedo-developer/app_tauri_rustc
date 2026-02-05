use crate::conexion::AppState;
use crate::model::Video;

#[tauri::command]
pub fn get_videos(state: tauri::State<AppState>) -> Result<Vec<Video>, String> {
    // Obtener conexión del pool
    let conn = state.db.get()
        .map_err(|e| format!("Error obteniendo conexión: {}", e))?;

    let mut stmt = conn
        .prepare("SELECT id, ruta, descripcion FROM tb_videos")
        .map_err(|e| format!("Error preparando consulta: {}", e))?;

    let video_iter = stmt
        .query_map([], |row| {
            Ok(Video {
                id: row.get(0)?,
                ruta: row.get(1)?,
                descripcion: row.get(2)?,
            })
        })
        .map_err(|e| format!("Error ejecutando consulta: {}", e))?;

    let mut videos = Vec::new();
    for video in video_iter {
        videos.push(video.map_err(|e| format!("Error mapeando video: {}", e))?);
    }

    eprintln!("Se recuperaron {} videos", videos.len());
    Ok(videos)
}

#[tauri::command]
pub fn check_nginx_status() -> Result<String, String> {
    // Verificar si Nginx responde
    match std::process::Command::new("curl")
        .args(&["-s", "-o", "/dev/null", "-w", "%{http_code}", "http://localhost:8080"])
        .output()
    {
        Ok(output) => {
            let status = String::from_utf8_lossy(&output.stdout).to_string();
            
            if status == "200" || status == "301" || status == "302" {
                eprintln!("🟢 Nginx está ACTIVO (HTTP {})", status);
                Ok(format!("Nginx está activo - HTTP {}", status))
            } else {
                eprintln!("🔴 Nginx NO responde correctamente (HTTP {})", status);
                Err(format!("Nginx no responde - HTTP {}", status))
            }
        }
        Err(e) => {
            eprintln!("🔴 Error conectando a Nginx: {}", e);
            Err(format!("Error: {}", e))
        }
    }
}
