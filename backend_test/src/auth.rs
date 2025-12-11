use actix_web::{dev::ServiceRequest, Error, HttpMessage};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::AppError;

/// JWT Claims structure
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,      // Subject (user id)
    pub username: String,
    pub role: String,
    pub exp: usize,       // Expiration time
    pub iat: usize,       // Issued at
}

/// Admin user model
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AdminUser {
    pub id: i64,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub email: String,
    pub role: String,
    pub created_at: String,
    pub last_login: Option<String>,
}

/// Login request
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Login response
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: AdminUserInfo,
    pub expires_in: u64,
}

/// Safe admin user info (no password)
#[derive(Debug, Serialize, Clone)]
pub struct AdminUserInfo {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub role: String,
}

impl From<AdminUser> for AdminUserInfo {
    fn from(user: AdminUser) -> Self {
        AdminUserInfo {
            id: user.id,
            username: user.username,
            email: user.email,
            role: user.role,
        }
    }
}

/// Create admin user request
#[derive(Debug, Deserialize)]
pub struct CreateAdminRequest {
    pub username: String,
    pub password: String,
    pub email: String,
    pub role: Option<String>,
}

/// Update admin user request
#[derive(Debug, Deserialize)]
pub struct UpdateAdminRequest {
    pub username: Option<String>,
    pub password: Option<String>,
    pub email: Option<String>,
    pub role: Option<String>,
}

/// Get JWT secret from environment
pub fn get_jwt_secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "super_secret_jwt_key_change_in_production".to_string())
}

/// Generate JWT token for a user
pub fn generate_token(user: &AdminUser) -> Result<String, AppError> {
    let secret = get_jwt_secret();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize;
    
    // Token expires in 24 hours
    let expiration = now + (24 * 60 * 60);
    
    let claims = Claims {
        sub: user.id.to_string(),
        username: user.username.clone(),
        role: user.role.clone(),
        exp: expiration,
        iat: now,
    };
    
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::AuthError(format!("Failed to generate token: {}", e)))
}

/// Verify and decode JWT token
pub fn verify_token(token: &str) -> Result<Claims, AppError> {
    let secret = get_jwt_secret();
    
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| AppError::AuthError(format!("Invalid token: {}", e)))
}

/// Hash password using bcrypt
pub fn hash_password(password: &str) -> Result<String, AppError> {
    bcrypt::hash(password, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::AuthError(format!("Failed to hash password: {}", e)))
}

/// Verify password against hash
pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    bcrypt::verify(password, hash)
        .map_err(|e| AppError::AuthError(format!("Failed to verify password: {}", e)))
}

/// JWT Validator for actix-web-httpauth
pub async fn jwt_validator(
    req: ServiceRequest,
    credentials: BearerAuth,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    match verify_token(credentials.token()) {
        Ok(claims) => {
            // Insert claims into request extensions so handlers can access them
            req.extensions_mut().insert(claims);
            Ok(req)
        }
        Err(e) => {
            let error = actix_web::error::ErrorUnauthorized(e.to_string());
            Err((error, req))
        }
    }
}
