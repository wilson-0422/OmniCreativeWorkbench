use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub project_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateTagForm {
    pub name: String,
    pub project_id: i64,
}
