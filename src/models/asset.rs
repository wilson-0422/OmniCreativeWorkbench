use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub id: i64,
    pub project_id: i64,
    pub filename: String,
    pub file_type: String,
    pub file_size: i64,
    pub storage_path: String,
    pub uploaded_by: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UploadAssetForm {
    pub project_id: i64,
    pub filename: String,
    pub file_type: String,
    pub file_size: i64,
}
