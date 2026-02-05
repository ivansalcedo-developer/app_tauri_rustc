use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

pub struct AppState {
    pub db: Pool<SqliteConnectionManager>,
}

impl AppState {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let db_path = get_db_path()?;

        eprintln!("Abriendo BD en: {:?}", db_path);

        // Crear el manager para el pool
        let manager = SqliteConnectionManager::file(&db_path);

        // Crear el pool con configuración personalizada
        let pool = Pool::builder()
            .max_size(5) // Máximo de conexiones en el pool
            .build(manager)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Habilitar foreign keys en todas las conexiones
        {
            let conn = pool.get()?;
            conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        }

        // Inicializar el esquema de la BD
        let state = AppState { db: pool };
        state.init_schema()?;

        eprintln!("Base de datos inicializada correctamente");

        Ok(state)
    }

    // Inicializar tablas
    pub fn init_schema(&self) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.db.get()?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS tb_videos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                ruta TEXT NOT NULL UNIQUE,
                descripcion TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );"
        )?;

        eprintln!("Tabla tb_videos creada o ya existe");

        Ok(())
    }
}

// Obtener la ruta de la BD según el ambiente
pub fn get_db_path() -> Result<String, Box<dyn std::error::Error>> {
    #[cfg(debug_assertions)]
    {
        Ok("videos.db".to_string())
    }

    #[cfg(not(debug_assertions))]
    {
        let app_dir = tauri::api::path::app_local_data_dir(&tauri::Config::default())
            .ok_or("No se pudo obtener directorio de la app")?;

        std::fs::create_dir_all(&app_dir)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        let db_path = app_dir.join("videos.db").to_string_lossy().to_string();
        Ok(db_path)
    }
}