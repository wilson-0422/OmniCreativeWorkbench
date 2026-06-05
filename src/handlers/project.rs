use actix_session::Session;
use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::AppState;
use crate::models::project::{CreateProjectForm, Project};
use crate::services::project_service;

pub async fn list(data: web::Data<AppState>, session: Session) -> HttpResponse {
    let db = data.db.lock().unwrap();
    let projects = project_service::get_all_projects(&db.conn).unwrap_or_default();
    let tags_map = project_service::get_tags_for_projects(&db.conn, &projects);

    let mut ctx = tera::Context::new();
    ctx.insert("projects", &projects);
    ctx.insert("tags_map", &tags_map);

    if let Ok(Some(username)) = session.get::<String>("username") {
        ctx.insert("username", &username);
    }
    if let Ok(Some(role)) = session.get::<String>("role") {
        ctx.insert("role", &role);
    }

    let html = data.tera.render("project/list.html", &ctx).unwrap_or_default();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn detail(
    data: web::Data<AppState>,
    session: Session,
    path: web::Path<i64>,
) -> HttpResponse {
    let project_id = path.into_inner();
    let db = data.db.lock().unwrap();

    match project_service::get_project_by_id(&db.conn, project_id) {
        Ok(project) => {
            let assets = project_service::get_project_assets(&db.conn, project_id).unwrap_or_default();
            let comments = project_service::get_project_comments(&db.conn, project_id).unwrap_or_default();
            let tags = project_service::get_project_tags(&db.conn, project_id).unwrap_or_default();

            let mut ctx = tera::Context::new();
            ctx.insert("project", &project);
            ctx.insert("assets", &assets);
            ctx.insert("comments", &comments);
            ctx.insert("tags", &tags);

            if let Ok(Some(username)) = session.get::<String>("username") {
                ctx.insert("username", &username);
            }
            if let Ok(Some(user_id)) = session.get::<String>("user_id") {
                ctx.insert("user_id", &user_id);
            }

            let html = data.tera.render("project/detail.html", &ctx).unwrap_or_default();
            HttpResponse::Ok().content_type("text/html").body(html)
        }
        Err(_) => HttpResponse::NotFound().body("项目未找到"),
    }
}

pub async fn create_page(data: web::Data<AppState>, session: Session) -> HttpResponse {
    let mut ctx = tera::Context::new();
    if let Ok(Some(username)) = session.get::<String>("username") {
        ctx.insert("username", &username);
    }
    let html = data.tera.render("project/create.html", &ctx).unwrap_or_default();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn create(
    data: web::Data<AppState>,
    session: Session,
    form: web::Form<CreateProjectForm>,
) -> HttpResponse {
    let user_id: Option<String> = session.get("user_id").unwrap_or(None);
    if user_id.is_none() {
        return HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish();
    }
    let creator_id: i64 = user_id.unwrap().parse().unwrap_or(1);

    let db = data.db.lock().unwrap();
    match project_service::create_project(
        &db.conn,
        &form.title,
        form.description.as_deref(),
        &form.project_type,
        creator_id,
        form.cover_image.as_deref(),
    ) {
        Ok(project) => HttpResponse::Found()
            .insert_header(("Location", format!("/projects/{}", project.id)))
            .finish(),
        Err(_) => HttpResponse::BadRequest().json(json!({"error": "创建项目失败"})),
    }
}

pub async fn api_list(data: web::Data<AppState>) -> HttpResponse {
    let db = data.db.lock().unwrap();
    match project_service::get_all_projects(&db.conn) {
        Ok(projects) => HttpResponse::Ok().json(json!({"projects": projects})),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "获取项目列表失败"})),
    }
}

pub async fn api_create(
    data: web::Data<AppState>,
    session: Session,
    form: web::Json<CreateProjectForm>,
) -> HttpResponse {
    let user_id: Option<String> = session.get("user_id").unwrap_or(None);
    if user_id.is_none() {
        return HttpResponse::Unauthorized().json(json!({"error": "请先登录"}));
    }
    let creator_id: i64 = user_id.unwrap().parse().unwrap_or(1);

    let db = data.db.lock().unwrap();
    match project_service::create_project(
        &db.conn,
        &form.title,
        form.description.as_deref(),
        &form.project_type,
        creator_id,
        form.cover_image.as_deref(),
    ) {
        Ok(project) => HttpResponse::Ok().json(json!({"project": project})),
        Err(_) => HttpResponse::BadRequest().json(json!({"error": "创建项目失败"})),
    }
}
