use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UserRole {
    ADMIN,
    CREATOR,
    REVIEWER,
}

impl UserRole {
    pub fn as_str(&self) -> &str {
        match self {
            UserRole::ADMIN => "ADMIN",
            UserRole::CREATOR => "CREATOR",
            UserRole::REVIEWER => "REVIEWER",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "ADMIN" => UserRole::ADMIN,
            "REVIEWER" => UserRole::REVIEWER,
            _ => UserRole::CREATOR,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub avatar: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterForm {
    pub username: String,
    pub email: String,
    pub password: String,
}
