mod auth;
mod db;
mod error;
mod handlers;
mod models;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer, middleware};
use actix_web_httpauth::middleware::HttpAuthentication;
use log::info;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load .env file if present
    let _ = dotenvy::dotenv();
    
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // Initialize database pool
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "portfolio.db".to_string());
    let pool = db::init_pool(&database_url).expect("Failed to create database pool");

    info!("🚀 Starting Portfolio API server at http://127.0.0.1:8080");
    info!("📁 Database: {}", database_url);
    info!("🔐 Admin login: POST /api/auth/login");
    info!("📊 Admin dashboard: GET /api/admin/dashboard (requires auth)");

    HttpServer::new(move || {
        // Configure CORS
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        // JWT authentication middleware
        let auth = HttpAuthentication::bearer(auth::jwt_validator);

        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(cors)
            .wrap(middleware::Logger::default())
            
            // ============ PUBLIC ROUTES ============
            // Health check
            .route("/api/health", web::get().to(handlers::health_check))
            // Portfolio summary (all data in one call)
            .route("/api/portfolio", web::get().to(handlers::get_portfolio_summary))
            // Profile routes (read-only public)
            .route("/api/profile", web::get().to(handlers::get_profile))
            // Project routes (read-only public)
            .route("/api/projects", web::get().to(handlers::get_projects))
            .route("/api/projects/featured", web::get().to(handlers::get_featured_projects))
            .route("/api/projects/{id}", web::get().to(handlers::get_project))
            // Skill routes (read-only public)
            .route("/api/skills", web::get().to(handlers::get_skills))
            .route("/api/skills/{id}", web::get().to(handlers::get_skill))
            // Experience routes (read-only public)
            .route("/api/experiences", web::get().to(handlers::get_experiences))
            .route("/api/experiences/{id}", web::get().to(handlers::get_experience))
            // Education routes (read-only public)
            .route("/api/education", web::get().to(handlers::get_education))
            .route("/api/education/{id}", web::get().to(handlers::get_education_by_id))
            // Contact form (public)
            .route("/api/contact", web::post().to(handlers::submit_contact))
            
            // ============ AUTH ROUTES ============
            .route("/api/auth/login", web::post().to(handlers::login))
            .route("/api/auth/logout", web::post().to(handlers::logout))
            
            // ============ PROTECTED ADMIN ROUTES ============
            .service(
                web::scope("/api/admin")
                    .wrap(auth)
                    // Dashboard
                    .route("/dashboard", web::get().to(handlers::get_dashboard_stats))
                    .route("/me", web::get().to(handlers::get_current_user))
                    // Admin user management
                    .route("/users", web::get().to(handlers::get_admin_users))
                    .route("/users", web::post().to(handlers::create_admin_user))
                    .route("/users/{id}", web::put().to(handlers::update_admin_user))
                    .route("/users/{id}", web::delete().to(handlers::delete_admin_user))
                    // Profile management
                    .route("/profile", web::post().to(handlers::create_profile))
                    .route("/profile/{id}", web::put().to(handlers::update_profile))
                    // Project management
                    .route("/projects", web::post().to(handlers::create_project))
                    .route("/projects/{id}", web::put().to(handlers::update_project))
                    .route("/projects/{id}", web::delete().to(handlers::delete_project))
                    // Skill management
                    .route("/skills", web::post().to(handlers::create_skill))
                    .route("/skills/{id}", web::put().to(handlers::update_skill))
                    .route("/skills/{id}", web::delete().to(handlers::delete_skill))
                    // Experience management
                    .route("/experiences", web::post().to(handlers::create_experience))
                    .route("/experiences/{id}", web::put().to(handlers::update_experience))
                    .route("/experiences/{id}", web::delete().to(handlers::delete_experience))
                    // Education management
                    .route("/education", web::post().to(handlers::create_education))
                    .route("/education/{id}", web::put().to(handlers::update_education))
                    .route("/education/{id}", web::delete().to(handlers::delete_education))
                    // Messages management
                    .route("/messages", web::get().to(handlers::get_messages))
                    .route("/messages/unread", web::get().to(handlers::get_unread_messages))
                    .route("/messages/{id}", web::get().to(handlers::get_message))
                    .route("/messages/{id}/read", web::put().to(handlers::mark_message_read))
                    .route("/messages/{id}", web::delete().to(handlers::delete_message))
            )
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}