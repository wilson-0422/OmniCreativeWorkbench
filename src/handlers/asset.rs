use actix_session::Session;
use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::AppState;
use crate::models::asset::UploadAssetForm;
use crate::services::asset_service;

pub async fn list(
    data: web::Data<AppState>,
    session: Session,
    query: web::Query<AssetListQuery>,
) -> HttpResponse {
    let project_id = query.project_id;
    let db = data.db.lock().unwrap();
    let assets = if project_id > 0 {
        asset_service::get_assets_by_project(&db.conn, project_id).unwrap_or_default()
    } else {
        asset_service::get_all_assets(&db.conn).unwrap_or_default()
    };

    let mut ctx = tera::Context::new();
    ctx.insert("assets", &assets);
    ctx.insert("project_id", &project_id);

    if let Ok(Some(username)) = session.get::<String>("username") {
        ctx.insert("username", &username);
    }

    let html = data.tera.render("asset/list.html", &ctx).unwrap_or_default();
    HttpResponse::Ok().content_type("text/html").body(html)
}

#[derive(Debug, serde::Deserialize)]
pub struct AssetListQuery {
    pub project_id: i64,
}

pub async fn detail(
    data: web::Data<AppState>,
    session: Session,
    path: web::Path<i64>,
) -> HttpResponse {
    let asset_id = path.into_inner();
    let db = data.db.lock().unwrap();

    match asset_service::get_asset_by_id(&db.conn, asset_id) {
        Ok(asset) => {
            let mut ctx = tera::Context::new();
            ctx.insert("asset", &asset);

            if let Ok(Some(username)) = session.get::<String>("username") {
                ctx.insert("username", &username);
            }

            let html = data.tera.render("asset/detail.html", &ctx).unwrap_or_default();
            HttpResponse::Ok().content_type("text/html").body(html)
        }
        Err(_) => HttpResponse::NotFound().body("资产未找到"),
    }
}

pub async fn upload_page(data: web::Data<AppState>, session: Session) -> HttpResponse {
    let db = data.db.lock().unwrap();
    let projects = crate::services::project_service::get_all_projects(&db.conn).unwrap_or_default();

    let mut ctx = tera::Context::new();
    ctx.insert("projects", &projects);

    if let Ok(Some(username)) = session.get::<String>("username") {
        ctx.insert("username", &username);
    }

    let html = data.tera.render("asset/upload.html", &ctx).unwrap_or_default();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn upload(
    data: web::Data<AppState>,
    session: Session,
    form: web::Form<UploadAssetForm>,
) -> HttpResponse {
    let user_id: Option<String> = session.get("user_id").unwrap_or(None);
    if user_id.is_none() {
        return HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish();
    }
    let uploaded_by: i64 = user_id.unwrap().parse().unwrap_or(1);

    let storage_path = format!("data/uploads/{}", form.filename);
    let db = data.db.lock().unwrap();

    match asset_service::create_asset(
        &db.conn,
        form.project_id,
        &form.filename,
        &form.file_type,
        form.file_size,
        &storage_path,
        uploaded_by,
    ) {
        Ok(asset) => HttpResponse::Found()
            .insert_header(("Location", format!("/assets/{}", asset.id)))
            .finish(),
        Err(_) => HttpResponse::BadRequest().json(json!({"error": "上传资产失败"})),
    }
}

pub async fn api_list(data: web::Data<AppState>, query: web::Query<AssetListQuery>) -> HttpResponse {
    let db = data.db.lock().unwrap();
    let assets = if query.project_id > 0 {
        asset_service::get_assets_by_project(&db.conn, query.project_id).unwrap_or_default()
    } else {
        asset_service::get_all_assets(&db.conn).unwrap_or_default()
    };
    HttpResponse::Ok().json(json!({"assets": assets}))
}
