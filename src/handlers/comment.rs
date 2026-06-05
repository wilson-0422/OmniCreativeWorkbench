use actix_session::Session;
use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::AppState;
use crate::models::comment::CreateCommentForm;
use crate::services::comment_service;

pub async fn create(
    data: web::Data<AppState>,
    session: Session,
    form: web::Form<CreateCommentForm>,
) -> HttpResponse {
    let user_id: Option<String> = session.get("user_id").unwrap_or(None);
    if user_id.is_none() {
        return HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish();
    }
    let author_id: i64 = user_id.unwrap().parse().unwrap_or(1);

    let db = data.db.lock().unwrap();
    match comment_service::create_comment(
        &db.conn,
        form.project_id,
        author_id,
        &form.content,
        form.parent_id,
    ) {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", format!("/projects/{}", form.project_id)))
            .finish(),
        Err(_) => HttpResponse::BadRequest().json(json!({"error": "评论失败"})),
    }
}

pub async fn api_create(
    data: web::Data<AppState>,
    session: Session,
    form: web::Json<CreateCommentForm>,
) -> HttpResponse {
    let user_id: Option<String> = session.get("user_id").unwrap_or(None);
    if user_id.is_none() {
        return HttpResponse::Unauthorized().json(json!({"error": "请先登录"}));
    }
    let author_id: i64 = user_id.unwrap().parse().unwrap_or(1);

    let db = data.db.lock().unwrap();
    match comment_service::create_comment(
        &db.conn,
        form.project_id,
        author_id,
        &form.content,
        form.parent_id,
    ) {
        Ok(comment) => HttpResponse::Ok().json(json!({"comment": comment})),
        Err(_) => HttpResponse::BadRequest().json(json!({"error": "评论失败"})),
    }
}

pub async fn api_list(
    data: web::Data<AppState>,
    path: web::Path<i64>,
) -> HttpResponse {
    let project_id = path.into_inner();
    let db = data.db.lock().unwrap();
    match comment_service::get_comments_by_project(&db.conn, project_id) {
        Ok(comments) => HttpResponse::Ok().json(json!({"comments": comments})),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "获取评论失败"})),
    }
}

pub async fn api_delete(
    data: web::Data<AppState>,
    session: Session,
    path: web::Path<i64>,
) -> HttpResponse {
    let user_id: Option<String> = session.get("user_id").unwrap_or(None);
    let role: Option<String> = session.get("role").unwrap_or(None);

    if user_id.is_none() {
        return HttpResponse::Unauthorized().json(json!({"error": "请先登录"}));
    }

    let comment_id = path.into_inner();
    let db = data.db.lock().unwrap();

    if role.as_deref() == Some("ADMIN") {
        match comment_service::delete_comment(&db.conn, comment_id) {
            Ok(_) => HttpResponse::Ok().json(json!({"message": "删除成功"})),
            Err(_) => HttpResponse::BadRequest().json(json!({"error": "删除失败"})),
        }
    } else {
        HttpResponse::Forbidden().json(json!({"error": "无权限删除评论"}))
    }
}
