use actix_files as fs;
use actix_session::{storage::CookieSessionStore, SessionMiddleware};
use actix_web::{web, App, HttpServer, cookie::Key};
use std::sync::Mutex;

mod config;
mod handlers;
mod middleware;
mod models;
mod routes;
mod seed;
mod services;

use config::database::Database;

pub struct AppState {
    pub db: Mutex<Database>,
    pub tera: tera::Tera,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();

    let db = Database::new("data/creative_studio.db").expect("Failed to initialize database");
    db.init_schema().expect("Failed to initialize schema");
    seed::init_seed_data(&db).expect("Failed to seed data");

    let db = Mutex::new(db);
    let tera = tera::Tera::new("templates/**/*").expect("Failed to initialize Tera");

    let data = web::Data::new(AppState { db, tera });

    let secret_key = Key::generate();

    println!("🚀 Pub Creative Studio starting on http://0.0.0.0:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(data.clone())
            .wrap(SessionMiddleware::new(
                CookieSessionStore::default(),
                secret_key.clone(),
            ))
            .service(fs::Files::new("/static", "static").show_files_listing())
            .configure(routes::configure)
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
