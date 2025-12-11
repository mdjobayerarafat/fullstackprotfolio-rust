use actix_web::{web, HttpResponse};
use crate::db::{self, DbPool};
use crate::error::AppError;
use crate::models::*;

// ============ PROFILE HANDLERS ============

/// GET /api/profile - Get the portfolio profile
pub async fn get_profile(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let profile = db::get_profile(&conn)?;
    
    match profile {
        Some(p) => Ok(HttpResponse::Ok().json(ApiResponse::success(p))),
        None => Ok(HttpResponse::Ok().json(ApiResponse::<Profile>::success(Profile {
            id: 0,
            name: String::new(),
            title: String::new(),
            bio: String::new(),
            email: String::new(),
            phone: None,
            location: None,
            avatar_url: None,
            resume_url: None,
            github_url: None,
            linkedin_url: None,
            twitter_url: None,
            website_url: None,
            created_at: String::new(),
            updated_at: String::new(),
        }))),
    }
}

/// POST /api/profile - Create the portfolio profile
pub async fn create_profile(
    pool: web::Data<DbPool>,
    body: web::Json<CreateProfileRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let profile = db::create_profile(&conn, &body)?;
    Ok(HttpResponse::Created().json(ApiResponse::success(profile)))
}

/// PUT /api/profile/{id} - Update the portfolio profile
pub async fn update_profile(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
    body: web::Json<UpdateProfileRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let profile = db::update_profile(&conn, path.into_inner(), &body)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(profile)))
}

// ============ PROJECT HANDLERS ============

/// GET /api/projects - Get all projects
pub async fn get_projects(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let projects = db::get_all_projects(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(projects)))
}

/// GET /api/projects/featured - Get featured projects
pub async fn get_featured_projects(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let projects = db::get_featured_projects(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(projects)))
}

/// GET /api/projects/{id} - Get a single project
pub async fn get_project(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let project = db::get_project_by_id(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(project)))
}

/// POST /api/projects - Create a new project
pub async fn create_project(
    pool: web::Data<DbPool>,
    body: web::Json<CreateProjectRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let project = db::create_project(&conn, &body)?;
    Ok(HttpResponse::Created().json(ApiResponse::success(project)))
}

/// PUT /api/projects/{id} - Update a project
pub async fn update_project(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
    body: web::Json<UpdateProjectRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let project = db::update_project(&conn, path.into_inner(), &body)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(project)))
}

/// DELETE /api/projects/{id} - Delete a project
pub async fn delete_project(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    db::delete_project(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Project deleted successfully"
    })))
}

// ============ SKILL HANDLERS ============

/// GET /api/skills - Get all skills
pub async fn get_skills(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let skills = db::get_all_skills(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(skills)))
}

/// GET /api/skills/{id} - Get a single skill
pub async fn get_skill(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let skill = db::get_skill_by_id(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(skill)))
}

/// POST /api/skills - Create a new skill
pub async fn create_skill(
    pool: web::Data<DbPool>,
    body: web::Json<CreateSkillRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let skill = db::create_skill(&conn, &body)?;
    Ok(HttpResponse::Created().json(ApiResponse::success(skill)))
}

/// PUT /api/skills/{id} - Update a skill
pub async fn update_skill(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
    body: web::Json<UpdateSkillRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let skill = db::update_skill(&conn, path.into_inner(), &body)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(skill)))
}

/// DELETE /api/skills/{id} - Delete a skill
pub async fn delete_skill(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    db::delete_skill(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Skill deleted successfully"
    })))
}

// ============ EXPERIENCE HANDLERS ============

/// GET /api/experiences - Get all experiences
pub async fn get_experiences(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let experiences = db::get_all_experiences(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(experiences)))
}

/// GET /api/experiences/{id} - Get a single experience
pub async fn get_experience(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let experience = db::get_experience_by_id(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(experience)))
}

/// POST /api/experiences - Create a new experience
pub async fn create_experience(
    pool: web::Data<DbPool>,
    body: web::Json<CreateExperienceRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let experience = db::create_experience(&conn, &body)?;
    Ok(HttpResponse::Created().json(ApiResponse::success(experience)))
}

/// PUT /api/experiences/{id} - Update an experience
pub async fn update_experience(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
    body: web::Json<UpdateExperienceRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let experience = db::update_experience(&conn, path.into_inner(), &body)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(experience)))
}

/// DELETE /api/experiences/{id} - Delete an experience
pub async fn delete_experience(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    db::delete_experience(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Experience deleted successfully"
    })))
}

// ============ EDUCATION HANDLERS ============

/// GET /api/education - Get all education entries
pub async fn get_education(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let education = db::get_all_education(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(education)))
}

/// GET /api/education/{id} - Get a single education entry
pub async fn get_education_by_id(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let education = db::get_education_by_id(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(education)))
}

/// POST /api/education - Create a new education entry
pub async fn create_education(
    pool: web::Data<DbPool>,
    body: web::Json<CreateEducationRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let education = db::create_education(&conn, &body)?;
    Ok(HttpResponse::Created().json(ApiResponse::success(education)))
}

/// PUT /api/education/{id} - Update an education entry
pub async fn update_education(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
    body: web::Json<UpdateEducationRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let education = db::update_education(&conn, path.into_inner(), &body)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(education)))
}

/// DELETE /api/education/{id} - Delete an education entry
pub async fn delete_education(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    db::delete_education(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Education entry deleted successfully"
    })))
}

// ============ CONTACT MESSAGE HANDLERS ============

/// GET /api/messages - Get all contact messages
pub async fn get_messages(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let messages = db::get_all_messages(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(messages)))
}

/// GET /api/messages/unread - Get unread messages
pub async fn get_unread_messages(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let messages = db::get_unread_messages(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(messages)))
}

/// GET /api/messages/{id} - Get a single message
pub async fn get_message(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let message = db::get_message_by_id(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(message)))
}

/// POST /api/contact - Submit a contact message (public endpoint)
pub async fn submit_contact(
    pool: web::Data<DbPool>,
    body: web::Json<CreateContactMessageRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let message = db::create_message(&conn, &body)?;
    Ok(HttpResponse::Created().json(ApiResponse::success(message)))
}

/// PUT /api/messages/{id}/read - Mark message as read
pub async fn mark_message_read(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let message = db::mark_message_as_read(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(message)))
}

/// DELETE /api/messages/{id} - Delete a message
pub async fn delete_message(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    db::delete_message(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Message deleted successfully"
    })))
}

// ============ HEALTH CHECK ============

/// GET /api/health - Health check endpoint
pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "message": "Portfolio API is running"
    }))
}

// ============ PORTFOLIO SUMMARY ============

/// GET /api/portfolio - Get complete portfolio data in one call
pub async fn get_portfolio_summary(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    
    let profile = db::get_profile(&conn)?;
    let projects = db::get_all_projects(&conn)?;
    let skills = db::get_all_skills(&conn)?;
    let experiences = db::get_all_experiences(&conn)?;
    let education = db::get_all_education(&conn)?;
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "profile": profile,
            "projects": projects,
            "skills": skills,
            "experiences": experiences,
            "education": education
        }
    })))
}

// ============ AUTH HANDLERS ============

use crate::auth::{
    AdminUserInfo, LoginRequest, LoginResponse, CreateAdminRequest, UpdateAdminRequest,
    generate_token, verify_password, Claims,
};
use actix_web::{HttpMessage, HttpRequest};

/// POST /api/auth/login - Admin login
pub async fn login(
    pool: web::Data<DbPool>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    
    // Find user by username
    let user = db::get_admin_by_username(&conn, &body.username)?
        .ok_or_else(|| AppError::AuthError("Invalid username or password".to_string()))?;
    
    // Verify password
    if !verify_password(&body.password, &user.password_hash)? {
        return Err(AppError::AuthError("Invalid username or password".to_string()));
    }
    
    // Update last login
    db::update_admin_last_login(&conn, user.id)?;
    
    // Generate JWT token
    let token = generate_token(&user)?;
    
    Ok(HttpResponse::Ok().json(ApiResponse::success(LoginResponse {
        token,
        user: AdminUserInfo::from(user),
        expires_in: 24 * 60 * 60, // 24 hours in seconds
    })))
}

/// GET /api/auth/me - Get current authenticated user
pub async fn get_current_user(req: HttpRequest) -> Result<HttpResponse, AppError> {
    let claims = req.extensions().get::<Claims>()
        .ok_or_else(|| AppError::AuthError("Not authenticated".to_string()))?
        .clone();
    
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "id": claims.sub,
        "username": claims.username,
        "role": claims.role
    }))))
}

/// POST /api/auth/logout - Logout (client-side token removal)
pub async fn logout() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Logged out successfully"
    }))
}

// ============ ADMIN USER MANAGEMENT ============

/// GET /api/admin/users - Get all admin users
pub async fn get_admin_users(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let users = db::get_all_admins(&conn)?;
    let user_infos: Vec<AdminUserInfo> = users.into_iter().map(AdminUserInfo::from).collect();
    Ok(HttpResponse::Ok().json(ApiResponse::success(user_infos)))
}

/// POST /api/admin/users - Create a new admin user
pub async fn create_admin_user(
    pool: web::Data<DbPool>,
    body: web::Json<CreateAdminRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let user = db::create_admin(&conn, &body)?;
    Ok(HttpResponse::Created().json(ApiResponse::success(AdminUserInfo::from(user))))
}

/// PUT /api/admin/users/{id} - Update an admin user
pub async fn update_admin_user(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
    body: web::Json<UpdateAdminRequest>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let user = db::update_admin(&conn, path.into_inner(), &body)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(AdminUserInfo::from(user))))
}

/// DELETE /api/admin/users/{id} - Delete an admin user
pub async fn delete_admin_user(
    pool: web::Data<DbPool>,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    db::delete_admin(&conn, path.into_inner())?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Admin user deleted successfully"
    })))
}

// ============ DASHBOARD ============

/// GET /api/admin/dashboard - Get dashboard stats
pub async fn get_dashboard_stats(pool: web::Data<DbPool>) -> Result<HttpResponse, AppError> {
    let conn = pool.get()?;
    let stats = db::get_dashboard_stats(&conn)?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(stats)))
}
