use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Video {
    pub id: i32,
    pub ruta: String,
    pub descripcion: String,
}