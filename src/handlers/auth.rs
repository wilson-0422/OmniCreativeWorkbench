use actix_session::Session;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;

use crate::AppState;
use crate::models::user::{LoginForm, RegisterForm};
use crate::services::auth_service;

pub async fn login_page(data: web::Data<AppState>, session: Session) -> HttpResponse {
    let mut ctx = tera::Context::new();
    if let Ok(Some(_)) = session.get::<String>("user_id") {
        return HttpResponse::Found()
            .insert_header(("Location", "/"))
            .finish();
    }
    let html = data.tera.render("login.html", &ctx).unwrap_or_default();
    HttpResponse::Ok().content_type("text/html").body(html)
}

pub async fn login(
    data: web::Data<AppState>,
    session: Session,
    form: web::Form<LoginForm>,
) -> HttpResponse {
    let db = data.db.lock().unwrap();
    match auth_service::verify_login(&db.conn, &form.username, &form.password) {
        Ok(user) => {
            session.insert("user_id", user.id.to_string()).unwrap();
            session.insert("username", user.username.clone()).unwrap();
            session.insert("role", user.role.clone()).unwrap();
            HttpResponse::Found()
                .insert_header(("Location", "/"))
                .finish()
        }
        Err(_) => {
            let mut ctx = tera::Context::new();
            ctx.insert("error", "用户名或密码错误");
            let html = data.tera.render("login.html", &ctx).unwrap_or_default();
            HttpResponse::Ok().content_type("text/html").body(html)
        }
    }
}

pub async fn logout(session: Session) -> HttpResponse {
    session.purge();
    HttpResponse::Found()
        .insert_header(("Location", "/login"))
        .finish()
}

pub async fn register(
    data: web::Data<AppState>,
    form: web::Form<RegisterForm>,
) -> HttpResponse {
    let db = data.db.lock().unwrap();
    match auth_service::create_user(&db.conn, &form.username, &form.email, &form.password, "CREATOR") {
        Ok(_) => HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish(),
        Err(_) => {
            HttpResponse::BadRequest().json(json!({"error": "注册失败，用户名或邮箱已存在"}))
        }
    }
}

pub async fn api_login(
    data: web::Data<AppState>,
    session: Session,
    form: web::Json<LoginForm>,
) -> HttpResponse {
    let db = data.db.lock().unwrap();
    match auth_service::verify_login(&db.conn, &form.username, &form.password) {
        Ok(user) => {
            session.insert("user_id", user.id.to_string()).unwrap();
            session.insert("username", user.username.clone()).unwrap();
            session.insert("role", user.role.clone()).unwrap();
            HttpResponse::Ok().json(json!({
                "message": "登录成功",
                "user": {
                    "id": user.id,
                    "username": user.username,
                    "role": user.role,
                }
            }))
        }
        Err(_) => HttpResponse::Unauthorized().json(json!({"error": "用户名或密码错误"})),
    }
}
