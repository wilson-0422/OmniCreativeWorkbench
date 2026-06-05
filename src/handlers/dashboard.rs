use actix_session::Session;
use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::AppState;
use crate::services::{project_service, asset_service, comment_service};

pub async fn index(data: web::Data<AppState>, session: Session) -> HttpResponse {
    let db = data.db.lock().unwrap();

    let total_users = project_service::count_users(&db.conn).unwrap_or(0);
    let total_projects = project_service::count_projects(&db.conn).unwrap_or(0);
    let total_assets = asset_service::count_assets(&db.conn).unwrap_or(0);
    let total_comments = comment_service::count_comments(&db.conn).unwrap_or(0);

    let recent_projects = project_service::get_recent_projects(&db.conn, 5).unwrap_or_default();

    let mut ctx = tera::Context::new();
    ctx.insert("total_users", &total_users);
    ctx.insert("total_projects", &total_projects);
    ctx.insert("total_assets", &total_assets);
    ctx.insert("total_comments", &total_comments);
    ctx.insert("recent_projects", &recent_projects);

    if let Ok(Some(username)) = session.get::<String>("username") {
        ctx.insert("username", &username);
    }
    if let Ok(Some(role)) = session.get::<String>("role") {
        ctx.insert("role", &role);
    }

    let html = data.tera.render("dashboard/index.html", &ctx).unwrap_or_default();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn api_stats(data: web::Data<AppState>) -> HttpResponse {
    let db = data.db.lock().unwrap();

    let total_users = project_service::count_users(&db.conn).unwrap_or(0);
    let total_projects = project_service::count_projects(&db.conn).unwrap_or(0);
    let total_assets = asset_service::count_assets(&db.conn).unwrap_or(0);
    let total_comments = comment_service::count_comments(&db.conn).unwrap_or(0);

    HttpResponse::Ok().json(json!({
        "total_users": total_users,
        "total_projects": total_projects,
        "total_assets": total_assets,
        "total_comments": total_comments,
    }))
}
