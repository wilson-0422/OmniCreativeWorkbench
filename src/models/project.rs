use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProjectType {
    WRITING,
    DESIGN,
    VIDEO,
    AUDIO,
}

impl ProjectType {
    pub fn as_str(&self) -> &str {
        match self {
            ProjectType::WRITING => "WRITING",
            ProjectType::DESIGN => "DESIGN",
            ProjectType::VIDEO => "VIDEO",
            ProjectType::AUDIO => "AUDIO",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "DESIGN" => ProjectType::DESIGN,
            "VIDEO" => ProjectType::VIDEO,
            "AUDIO" => ProjectType::AUDIO,
            _ => ProjectType::WRITING,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProjectStatus {
    DRAFT,
    IN_PROGRESS,
    REVIEW,
    PUBLISHED,
}

impl ProjectStatus {
    pub fn as_str(&self) -> &str {
        match self {
            ProjectStatus::DRAFT => "DRAFT",
            ProjectStatus::IN_PROGRESS => "IN_PROGRESS",
            ProjectStatus::REVIEW => "REVIEW",
            ProjectStatus::PUBLISHED => "PUBLISHED",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "IN_PROGRESS" => ProjectStatus::IN_PROGRESS,
            "REVIEW" => ProjectStatus::REVIEW,
            "PUBLISHED" => ProjectStatus::PUBLISHED,
            _ => ProjectStatus::DRAFT,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub creator_id: i64,
    pub project_type: String,
    pub status: String,
    pub cover_image: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectForm {
    pub title: String,
    pub description: Option<String>,
    pub project_type: String,
    pub cover_image: Option<String>,
}
