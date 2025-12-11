use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, OptionalExtension};

use crate::error::AppError;
use crate::models::*;

pub type DbPool = Pool<SqliteConnectionManager>;
pub type DbConn = PooledConnection<SqliteConnectionManager>;

/// Initialize the database connection pool
pub fn init_pool(database_url: &str) -> Result<DbPool, AppError> {
    let manager = SqliteConnectionManager::file(database_url);
    let pool = Pool::builder()
        .max_size(10)
        .build(manager)
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
    
    // Initialize tables
    let conn = pool.get()?;
    init_tables(&conn)?;
    
    Ok(pool)
}

/// Create all required tables
fn init_tables(conn: &DbConn) -> Result<(), AppError> {
    // Profile table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            title TEXT NOT NULL,
            bio TEXT NOT NULL,
            email TEXT NOT NULL,
            phone TEXT,
            location TEXT,
            avatar_url TEXT,
            resume_url TEXT,
            github_url TEXT,
            linkedin_url TEXT,
            twitter_url TEXT,
            website_url TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Projects table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS projects (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            short_description TEXT,
            image_url TEXT,
            live_url TEXT,
            github_url TEXT,
            technologies TEXT NOT NULL,
            category TEXT,
            featured INTEGER NOT NULL DEFAULT 0,
            display_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Skills table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS skills (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            category TEXT NOT NULL,
            proficiency INTEGER NOT NULL,
            icon_url TEXT,
            display_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Experience table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS experiences (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            company TEXT NOT NULL,
            position TEXT NOT NULL,
            description TEXT NOT NULL,
            location TEXT,
            start_date TEXT NOT NULL,
            end_date TEXT,
            is_current INTEGER NOT NULL DEFAULT 0,
            company_url TEXT,
            company_logo_url TEXT,
            technologies TEXT,
            display_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Education table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS education (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            institution TEXT NOT NULL,
            degree TEXT NOT NULL,
            field_of_study TEXT NOT NULL,
            description TEXT,
            location TEXT,
            start_date TEXT NOT NULL,
            end_date TEXT,
            gpa TEXT,
            institution_url TEXT,
            institution_logo_url TEXT,
            display_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Contact messages table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS contact_messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            email TEXT NOT NULL,
            subject TEXT,
            message TEXT NOT NULL,
            is_read INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Admin users table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS admin_users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE,
            role TEXT NOT NULL DEFAULT 'admin',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            last_login TEXT
        )",
        [],
    )?;

    // Create default admin user if none exists (password: admin123)
    let admin_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM admin_users",
        [],
        |row| row.get(0),
    )?;
    
    if admin_count == 0 {
        // Generate proper bcrypt hash for default password
        let default_password = "admin123";
        let default_hash = bcrypt::hash(default_password, bcrypt::DEFAULT_COST)
            .expect("Failed to hash default password");
        conn.execute(
            "INSERT INTO admin_users (username, password_hash, email, role) VALUES (?1, ?2, ?3, ?4)",
            params!["admin", default_hash, "admin@example.com", "admin"],
        )?;
        log::info!("Created default admin user (username: admin, password: admin123)");
    }

    Ok(())
}

// ============ PROFILE OPERATIONS ============

pub fn get_profile(conn: &DbConn) -> Result<Option<Profile>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, title, bio, email, phone, location, avatar_url, resume_url,
                github_url, linkedin_url, twitter_url, website_url, created_at, updated_at
         FROM profiles LIMIT 1"
    )?;

    let profile = stmt.query_row([], |row| {
        Ok(Profile {
            id: row.get(0)?,
            name: row.get(1)?,
            title: row.get(2)?,
            bio: row.get(3)?,
            email: row.get(4)?,
            phone: row.get(5)?,
            location: row.get(6)?,
            avatar_url: row.get(7)?,
            resume_url: row.get(8)?,
            github_url: row.get(9)?,
            linkedin_url: row.get(10)?,
            twitter_url: row.get(11)?,
            website_url: row.get(12)?,
            created_at: row.get(13)?,
            updated_at: row.get(14)?,
        })
    }).optional()?;

    Ok(profile)
}

pub fn create_profile(conn: &DbConn, req: &CreateProfileRequest) -> Result<Profile, AppError> {
    conn.execute(
        "INSERT INTO profiles (name, title, bio, email, phone, location, avatar_url, resume_url,
                               github_url, linkedin_url, twitter_url, website_url)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            req.name, req.title, req.bio, req.email, req.phone, req.location,
            req.avatar_url, req.resume_url, req.github_url, req.linkedin_url,
            req.twitter_url, req.website_url
        ],
    )?;

    let id = conn.last_insert_rowid();
    get_profile_by_id(conn, id)
}

pub fn get_profile_by_id(conn: &DbConn, id: i64) -> Result<Profile, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, title, bio, email, phone, location, avatar_url, resume_url,
                github_url, linkedin_url, twitter_url, website_url, created_at, updated_at
         FROM profiles WHERE id = ?1"
    )?;

    stmt.query_row([id], |row| {
        Ok(Profile {
            id: row.get(0)?,
            name: row.get(1)?,
            title: row.get(2)?,
            bio: row.get(3)?,
            email: row.get(4)?,
            phone: row.get(5)?,
            location: row.get(6)?,
            avatar_url: row.get(7)?,
            resume_url: row.get(8)?,
            github_url: row.get(9)?,
            linkedin_url: row.get(10)?,
            twitter_url: row.get(11)?,
            website_url: row.get(12)?,
            created_at: row.get(13)?,
            updated_at: row.get(14)?,
        })
    }).map_err(|_| AppError::NotFound("Profile not found".to_string()))
}

pub fn update_profile(conn: &DbConn, id: i64, req: &UpdateProfileRequest) -> Result<Profile, AppError> {
    let current = get_profile_by_id(conn, id)?;

    conn.execute(
        "UPDATE profiles SET
            name = ?1, title = ?2, bio = ?3, email = ?4, phone = ?5, location = ?6,
            avatar_url = ?7, resume_url = ?8, github_url = ?9, linkedin_url = ?10,
            twitter_url = ?11, website_url = ?12, updated_at = datetime('now')
         WHERE id = ?13",
        params![
            req.name.as_ref().unwrap_or(&current.name),
            req.title.as_ref().unwrap_or(&current.title),
            req.bio.as_ref().unwrap_or(&current.bio),
            req.email.as_ref().unwrap_or(&current.email),
            req.phone.as_ref().or(current.phone.as_ref()),
            req.location.as_ref().or(current.location.as_ref()),
            req.avatar_url.as_ref().or(current.avatar_url.as_ref()),
            req.resume_url.as_ref().or(current.resume_url.as_ref()),
            req.github_url.as_ref().or(current.github_url.as_ref()),
            req.linkedin_url.as_ref().or(current.linkedin_url.as_ref()),
            req.twitter_url.as_ref().or(current.twitter_url.as_ref()),
            req.website_url.as_ref().or(current.website_url.as_ref()),
            id
        ],
    )?;

    get_profile_by_id(conn, id)
}

// ============ PROJECT OPERATIONS ============

pub fn get_all_projects(conn: &DbConn) -> Result<Vec<Project>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, short_description, image_url, live_url, github_url,
                technologies, category, featured, display_order, created_at, updated_at
         FROM projects ORDER BY display_order ASC, created_at DESC"
    )?;

    let projects = stmt.query_map([], |row| {
        Ok(Project {
            id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            short_description: row.get(3)?,
            image_url: row.get(4)?,
            live_url: row.get(5)?,
            github_url: row.get(6)?,
            technologies: row.get(7)?,
            category: row.get(8)?,
            featured: row.get::<_, i32>(9)? != 0,
            display_order: row.get(10)?,
            created_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(projects)
}

pub fn get_featured_projects(conn: &DbConn) -> Result<Vec<Project>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, short_description, image_url, live_url, github_url,
                technologies, category, featured, display_order, created_at, updated_at
         FROM projects WHERE featured = 1 ORDER BY display_order ASC"
    )?;

    let projects = stmt.query_map([], |row| {
        Ok(Project {
            id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            short_description: row.get(3)?,
            image_url: row.get(4)?,
            live_url: row.get(5)?,
            github_url: row.get(6)?,
            technologies: row.get(7)?,
            category: row.get(8)?,
            featured: row.get::<_, i32>(9)? != 0,
            display_order: row.get(10)?,
            created_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(projects)
}

pub fn get_project_by_id(conn: &DbConn, id: i64) -> Result<Project, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, short_description, image_url, live_url, github_url,
                technologies, category, featured, display_order, created_at, updated_at
         FROM projects WHERE id = ?1"
    )?;

    stmt.query_row([id], |row| {
        Ok(Project {
            id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            short_description: row.get(3)?,
            image_url: row.get(4)?,
            live_url: row.get(5)?,
            github_url: row.get(6)?,
            technologies: row.get(7)?,
            category: row.get(8)?,
            featured: row.get::<_, i32>(9)? != 0,
            display_order: row.get(10)?,
            created_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    }).map_err(|_| AppError::NotFound("Project not found".to_string()))
}

pub fn create_project(conn: &DbConn, req: &CreateProjectRequest) -> Result<Project, AppError> {
    conn.execute(
        "INSERT INTO projects (title, description, short_description, image_url, live_url,
                               github_url, technologies, category, featured, display_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            req.title, req.description, req.short_description, req.image_url, req.live_url,
            req.github_url, req.technologies, req.category,
            req.featured.unwrap_or(false) as i32,
            req.display_order.unwrap_or(0)
        ],
    )?;

    let id = conn.last_insert_rowid();
    get_project_by_id(conn, id)
}

pub fn update_project(conn: &DbConn, id: i64, req: &UpdateProjectRequest) -> Result<Project, AppError> {
    let current = get_project_by_id(conn, id)?;

    conn.execute(
        "UPDATE projects SET
            title = ?1, description = ?2, short_description = ?3, image_url = ?4,
            live_url = ?5, github_url = ?6, technologies = ?7, category = ?8,
            featured = ?9, display_order = ?10, updated_at = datetime('now')
         WHERE id = ?11",
        params![
            req.title.as_ref().unwrap_or(&current.title),
            req.description.as_ref().unwrap_or(&current.description),
            req.short_description.as_ref().or(current.short_description.as_ref()),
            req.image_url.as_ref().or(current.image_url.as_ref()),
            req.live_url.as_ref().or(current.live_url.as_ref()),
            req.github_url.as_ref().or(current.github_url.as_ref()),
            req.technologies.as_ref().unwrap_or(&current.technologies),
            req.category.as_ref().or(current.category.as_ref()),
            req.featured.unwrap_or(current.featured) as i32,
            req.display_order.unwrap_or(current.display_order),
            id
        ],
    )?;

    get_project_by_id(conn, id)
}

pub fn delete_project(conn: &DbConn, id: i64) -> Result<(), AppError> {
    let rows = conn.execute("DELETE FROM projects WHERE id = ?1", [id])?;
    if rows == 0 {
        return Err(AppError::NotFound("Project not found".to_string()));
    }
    Ok(())
}

// ============ SKILL OPERATIONS ============

pub fn get_all_skills(conn: &DbConn) -> Result<Vec<Skill>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, category, proficiency, icon_url, display_order, created_at
         FROM skills ORDER BY category, display_order ASC"
    )?;

    let skills = stmt.query_map([], |row| {
        Ok(Skill {
            id: row.get(0)?,
            name: row.get(1)?,
            category: row.get(2)?,
            proficiency: row.get(3)?,
            icon_url: row.get(4)?,
            display_order: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(skills)
}

pub fn get_skill_by_id(conn: &DbConn, id: i64) -> Result<Skill, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, category, proficiency, icon_url, display_order, created_at
         FROM skills WHERE id = ?1"
    )?;

    stmt.query_row([id], |row| {
        Ok(Skill {
            id: row.get(0)?,
            name: row.get(1)?,
            category: row.get(2)?,
            proficiency: row.get(3)?,
            icon_url: row.get(4)?,
            display_order: row.get(5)?,
            created_at: row.get(6)?,
        })
    }).map_err(|_| AppError::NotFound("Skill not found".to_string()))
}

pub fn create_skill(conn: &DbConn, req: &CreateSkillRequest) -> Result<Skill, AppError> {
    if req.proficiency < 1 || req.proficiency > 100 {
        return Err(AppError::InvalidInput("Proficiency must be between 1 and 100".to_string()));
    }

    conn.execute(
        "INSERT INTO skills (name, category, proficiency, icon_url, display_order)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            req.name, req.category, req.proficiency, req.icon_url,
            req.display_order.unwrap_or(0)
        ],
    )?;

    let id = conn.last_insert_rowid();
    get_skill_by_id(conn, id)
}

pub fn update_skill(conn: &DbConn, id: i64, req: &UpdateSkillRequest) -> Result<Skill, AppError> {
    let current = get_skill_by_id(conn, id)?;

    let proficiency = req.proficiency.unwrap_or(current.proficiency);
    if proficiency < 1 || proficiency > 100 {
        return Err(AppError::InvalidInput("Proficiency must be between 1 and 100".to_string()));
    }

    conn.execute(
        "UPDATE skills SET name = ?1, category = ?2, proficiency = ?3, icon_url = ?4, display_order = ?5
         WHERE id = ?6",
        params![
            req.name.as_ref().unwrap_or(&current.name),
            req.category.as_ref().unwrap_or(&current.category),
            proficiency,
            req.icon_url.as_ref().or(current.icon_url.as_ref()),
            req.display_order.unwrap_or(current.display_order),
            id
        ],
    )?;

    get_skill_by_id(conn, id)
}

pub fn delete_skill(conn: &DbConn, id: i64) -> Result<(), AppError> {
    let rows = conn.execute("DELETE FROM skills WHERE id = ?1", [id])?;
    if rows == 0 {
        return Err(AppError::NotFound("Skill not found".to_string()));
    }
    Ok(())
}

// ============ EXPERIENCE OPERATIONS ============

pub fn get_all_experiences(conn: &DbConn) -> Result<Vec<Experience>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, company, position, description, location, start_date, end_date, is_current,
                company_url, company_logo_url, technologies, display_order, created_at
         FROM experiences ORDER BY is_current DESC, start_date DESC"
    )?;

    let experiences = stmt.query_map([], |row| {
        Ok(Experience {
            id: row.get(0)?,
            company: row.get(1)?,
            position: row.get(2)?,
            description: row.get(3)?,
            location: row.get(4)?,
            start_date: row.get(5)?,
            end_date: row.get(6)?,
            is_current: row.get::<_, i32>(7)? != 0,
            company_url: row.get(8)?,
            company_logo_url: row.get(9)?,
            technologies: row.get(10)?,
            display_order: row.get(11)?,
            created_at: row.get(12)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(experiences)
}

pub fn get_experience_by_id(conn: &DbConn, id: i64) -> Result<Experience, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, company, position, description, location, start_date, end_date, is_current,
                company_url, company_logo_url, technologies, display_order, created_at
         FROM experiences WHERE id = ?1"
    )?;

    stmt.query_row([id], |row| {
        Ok(Experience {
            id: row.get(0)?,
            company: row.get(1)?,
            position: row.get(2)?,
            description: row.get(3)?,
            location: row.get(4)?,
            start_date: row.get(5)?,
            end_date: row.get(6)?,
            is_current: row.get::<_, i32>(7)? != 0,
            company_url: row.get(8)?,
            company_logo_url: row.get(9)?,
            technologies: row.get(10)?,
            display_order: row.get(11)?,
            created_at: row.get(12)?,
        })
    }).map_err(|_| AppError::NotFound("Experience not found".to_string()))
}

pub fn create_experience(conn: &DbConn, req: &CreateExperienceRequest) -> Result<Experience, AppError> {
    conn.execute(
        "INSERT INTO experiences (company, position, description, location, start_date, end_date,
                                  is_current, company_url, company_logo_url, technologies, display_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            req.company, req.position, req.description, req.location, req.start_date,
            req.end_date, req.is_current.unwrap_or(false) as i32,
            req.company_url, req.company_logo_url, req.technologies,
            req.display_order.unwrap_or(0)
        ],
    )?;

    let id = conn.last_insert_rowid();
    get_experience_by_id(conn, id)
}

pub fn update_experience(conn: &DbConn, id: i64, req: &UpdateExperienceRequest) -> Result<Experience, AppError> {
    let current = get_experience_by_id(conn, id)?;

    conn.execute(
        "UPDATE experiences SET
            company = ?1, position = ?2, description = ?3, location = ?4, start_date = ?5,
            end_date = ?6, is_current = ?7, company_url = ?8, company_logo_url = ?9,
            technologies = ?10, display_order = ?11
         WHERE id = ?12",
        params![
            req.company.as_ref().unwrap_or(&current.company),
            req.position.as_ref().unwrap_or(&current.position),
            req.description.as_ref().unwrap_or(&current.description),
            req.location.as_ref().or(current.location.as_ref()),
            req.start_date.as_ref().unwrap_or(&current.start_date),
            req.end_date.as_ref().or(current.end_date.as_ref()),
            req.is_current.unwrap_or(current.is_current) as i32,
            req.company_url.as_ref().or(current.company_url.as_ref()),
            req.company_logo_url.as_ref().or(current.company_logo_url.as_ref()),
            req.technologies.as_ref().or(current.technologies.as_ref()),
            req.display_order.unwrap_or(current.display_order),
            id
        ],
    )?;

    get_experience_by_id(conn, id)
}

pub fn delete_experience(conn: &DbConn, id: i64) -> Result<(), AppError> {
    let rows = conn.execute("DELETE FROM experiences WHERE id = ?1", [id])?;
    if rows == 0 {
        return Err(AppError::NotFound("Experience not found".to_string()));
    }
    Ok(())
}

// ============ EDUCATION OPERATIONS ============

pub fn get_all_education(conn: &DbConn) -> Result<Vec<Education>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, institution, degree, field_of_study, description, location, start_date,
                end_date, gpa, institution_url, institution_logo_url, display_order, created_at
         FROM education ORDER BY start_date DESC"
    )?;

    let education = stmt.query_map([], |row| {
        Ok(Education {
            id: row.get(0)?,
            institution: row.get(1)?,
            degree: row.get(2)?,
            field_of_study: row.get(3)?,
            description: row.get(4)?,
            location: row.get(5)?,
            start_date: row.get(6)?,
            end_date: row.get(7)?,
            gpa: row.get(8)?,
            institution_url: row.get(9)?,
            institution_logo_url: row.get(10)?,
            display_order: row.get(11)?,
            created_at: row.get(12)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(education)
}

pub fn get_education_by_id(conn: &DbConn, id: i64) -> Result<Education, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, institution, degree, field_of_study, description, location, start_date,
                end_date, gpa, institution_url, institution_logo_url, display_order, created_at
         FROM education WHERE id = ?1"
    )?;

    stmt.query_row([id], |row| {
        Ok(Education {
            id: row.get(0)?,
            institution: row.get(1)?,
            degree: row.get(2)?,
            field_of_study: row.get(3)?,
            description: row.get(4)?,
            location: row.get(5)?,
            start_date: row.get(6)?,
            end_date: row.get(7)?,
            gpa: row.get(8)?,
            institution_url: row.get(9)?,
            institution_logo_url: row.get(10)?,
            display_order: row.get(11)?,
            created_at: row.get(12)?,
        })
    }).map_err(|_| AppError::NotFound("Education not found".to_string()))
}

pub fn create_education(conn: &DbConn, req: &CreateEducationRequest) -> Result<Education, AppError> {
    conn.execute(
        "INSERT INTO education (institution, degree, field_of_study, description, location,
                                start_date, end_date, gpa, institution_url, institution_logo_url, display_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            req.institution, req.degree, req.field_of_study, req.description, req.location,
            req.start_date, req.end_date, req.gpa, req.institution_url, req.institution_logo_url,
            req.display_order.unwrap_or(0)
        ],
    )?;

    let id = conn.last_insert_rowid();
    get_education_by_id(conn, id)
}

pub fn update_education(conn: &DbConn, id: i64, req: &UpdateEducationRequest) -> Result<Education, AppError> {
    let current = get_education_by_id(conn, id)?;

    conn.execute(
        "UPDATE education SET
            institution = ?1, degree = ?2, field_of_study = ?3, description = ?4, location = ?5,
            start_date = ?6, end_date = ?7, gpa = ?8, institution_url = ?9, institution_logo_url = ?10,
            display_order = ?11
         WHERE id = ?12",
        params![
            req.institution.as_ref().unwrap_or(&current.institution),
            req.degree.as_ref().unwrap_or(&current.degree),
            req.field_of_study.as_ref().unwrap_or(&current.field_of_study),
            req.description.as_ref().or(current.description.as_ref()),
            req.location.as_ref().or(current.location.as_ref()),
            req.start_date.as_ref().unwrap_or(&current.start_date),
            req.end_date.as_ref().or(current.end_date.as_ref()),
            req.gpa.as_ref().or(current.gpa.as_ref()),
            req.institution_url.as_ref().or(current.institution_url.as_ref()),
            req.institution_logo_url.as_ref().or(current.institution_logo_url.as_ref()),
            req.display_order.unwrap_or(current.display_order),
            id
        ],
    )?;

    get_education_by_id(conn, id)
}

pub fn delete_education(conn: &DbConn, id: i64) -> Result<(), AppError> {
    let rows = conn.execute("DELETE FROM education WHERE id = ?1", [id])?;
    if rows == 0 {
        return Err(AppError::NotFound("Education not found".to_string()));
    }
    Ok(())
}

// ============ CONTACT MESSAGE OPERATIONS ============

pub fn get_all_messages(conn: &DbConn) -> Result<Vec<ContactMessage>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, email, subject, message, is_read, created_at
         FROM contact_messages ORDER BY created_at DESC"
    )?;

    let messages = stmt.query_map([], |row| {
        Ok(ContactMessage {
            id: row.get(0)?,
            name: row.get(1)?,
            email: row.get(2)?,
            subject: row.get(3)?,
            message: row.get(4)?,
            is_read: row.get::<_, i32>(5)? != 0,
            created_at: row.get(6)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(messages)
}

pub fn get_unread_messages(conn: &DbConn) -> Result<Vec<ContactMessage>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, email, subject, message, is_read, created_at
         FROM contact_messages WHERE is_read = 0 ORDER BY created_at DESC"
    )?;

    let messages = stmt.query_map([], |row| {
        Ok(ContactMessage {
            id: row.get(0)?,
            name: row.get(1)?,
            email: row.get(2)?,
            subject: row.get(3)?,
            message: row.get(4)?,
            is_read: row.get::<_, i32>(5)? != 0,
            created_at: row.get(6)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(messages)
}

pub fn get_message_by_id(conn: &DbConn, id: i64) -> Result<ContactMessage, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, email, subject, message, is_read, created_at
         FROM contact_messages WHERE id = ?1"
    )?;

    stmt.query_row([id], |row| {
        Ok(ContactMessage {
            id: row.get(0)?,
            name: row.get(1)?,
            email: row.get(2)?,
            subject: row.get(3)?,
            message: row.get(4)?,
            is_read: row.get::<_, i32>(5)? != 0,
            created_at: row.get(6)?,
        })
    }).map_err(|_| AppError::NotFound("Message not found".to_string()))
}

pub fn create_message(conn: &DbConn, req: &CreateContactMessageRequest) -> Result<ContactMessage, AppError> {
    conn.execute(
        "INSERT INTO contact_messages (name, email, subject, message)
         VALUES (?1, ?2, ?3, ?4)",
        params![req.name, req.email, req.subject, req.message],
    )?;

    let id = conn.last_insert_rowid();
    get_message_by_id(conn, id)
}

pub fn mark_message_as_read(conn: &DbConn, id: i64) -> Result<ContactMessage, AppError> {
    let rows = conn.execute("UPDATE contact_messages SET is_read = 1 WHERE id = ?1", [id])?;
    if rows == 0 {
        return Err(AppError::NotFound("Message not found".to_string()));
    }
    get_message_by_id(conn, id)
}

pub fn delete_message(conn: &DbConn, id: i64) -> Result<(), AppError> {
    let rows = conn.execute("DELETE FROM contact_messages WHERE id = ?1", [id])?;
    if rows == 0 {
        return Err(AppError::NotFound("Message not found".to_string()));
    }
    Ok(())
}

// ============ ADMIN USER OPERATIONS ============

use crate::auth::{AdminUser, CreateAdminRequest, UpdateAdminRequest, hash_password};

pub fn get_admin_by_username(conn: &DbConn, username: &str) -> Result<Option<AdminUser>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, username, password_hash, email, role, created_at, last_login
         FROM admin_users WHERE username = ?1"
    )?;

    let user = stmt.query_row([username], |row| {
        Ok(AdminUser {
            id: row.get(0)?,
            username: row.get(1)?,
            password_hash: row.get(2)?,
            email: row.get(3)?,
            role: row.get(4)?,
            created_at: row.get(5)?,
            last_login: row.get(6)?,
        })
    }).optional()?;

    Ok(user)
}

pub fn get_admin_by_id(conn: &DbConn, id: i64) -> Result<AdminUser, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, username, password_hash, email, role, created_at, last_login
         FROM admin_users WHERE id = ?1"
    )?;

    stmt.query_row([id], |row| {
        Ok(AdminUser {
            id: row.get(0)?,
            username: row.get(1)?,
            password_hash: row.get(2)?,
            email: row.get(3)?,
            role: row.get(4)?,
            created_at: row.get(5)?,
            last_login: row.get(6)?,
        })
    }).map_err(|_| AppError::NotFound("Admin user not found".to_string()))
}

pub fn get_all_admins(conn: &DbConn) -> Result<Vec<AdminUser>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, username, password_hash, email, role, created_at, last_login
         FROM admin_users ORDER BY id"
    )?;

    let users = stmt.query_map([], |row| {
        Ok(AdminUser {
            id: row.get(0)?,
            username: row.get(1)?,
            password_hash: row.get(2)?,
            email: row.get(3)?,
            role: row.get(4)?,
            created_at: row.get(5)?,
            last_login: row.get(6)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;

    Ok(users)
}

pub fn create_admin(conn: &DbConn, req: &CreateAdminRequest) -> Result<AdminUser, AppError> {
    let password_hash = hash_password(&req.password)?;
    let role = req.role.clone().unwrap_or_else(|| "admin".to_string());
    
    conn.execute(
        "INSERT INTO admin_users (username, password_hash, email, role) VALUES (?1, ?2, ?3, ?4)",
        params![req.username, password_hash, req.email, role],
    )?;

    let id = conn.last_insert_rowid();
    get_admin_by_id(conn, id)
}

pub fn update_admin(conn: &DbConn, id: i64, req: &UpdateAdminRequest) -> Result<AdminUser, AppError> {
    let current = get_admin_by_id(conn, id)?;
    
    let username = req.username.clone().unwrap_or(current.username);
    let email = req.email.clone().unwrap_or(current.email);
    let role = req.role.clone().unwrap_or(current.role);
    
    let password_hash = if let Some(ref new_password) = req.password {
        hash_password(new_password)?
    } else {
        current.password_hash
    };

    conn.execute(
        "UPDATE admin_users SET username = ?1, password_hash = ?2, email = ?3, role = ?4 WHERE id = ?5",
        params![username, password_hash, email, role, id],
    )?;

    get_admin_by_id(conn, id)
}

pub fn delete_admin(conn: &DbConn, id: i64) -> Result<(), AppError> {
    // Prevent deleting the last admin
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM admin_users", [], |row| row.get(0))?;
    if count <= 1 {
        return Err(AppError::InvalidInput("Cannot delete the last admin user".to_string()));
    }
    
    let rows = conn.execute("DELETE FROM admin_users WHERE id = ?1", [id])?;
    if rows == 0 {
        return Err(AppError::NotFound("Admin user not found".to_string()));
    }
    Ok(())
}

pub fn update_admin_last_login(conn: &DbConn, id: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE admin_users SET last_login = datetime('now') WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

// ============ DASHBOARD STATS ============

#[derive(Debug, serde::Serialize)]
pub struct DashboardStats {
    pub total_projects: i64,
    pub total_skills: i64,
    pub total_experiences: i64,
    pub total_education: i64,
    pub total_messages: i64,
    pub unread_messages: i64,
}

pub fn get_dashboard_stats(conn: &DbConn) -> Result<DashboardStats, AppError> {
    let total_projects: i64 = conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;
    let total_skills: i64 = conn.query_row("SELECT COUNT(*) FROM skills", [], |r| r.get(0))?;
    let total_experiences: i64 = conn.query_row("SELECT COUNT(*) FROM experiences", [], |r| r.get(0))?;
    let total_education: i64 = conn.query_row("SELECT COUNT(*) FROM education", [], |r| r.get(0))?;
    let total_messages: i64 = conn.query_row("SELECT COUNT(*) FROM contact_messages", [], |r| r.get(0))?;
    let unread_messages: i64 = conn.query_row("SELECT COUNT(*) FROM contact_messages WHERE is_read = 0", [], |r| r.get(0))?;

    Ok(DashboardStats {
        total_projects,
        total_skills,
        total_experiences,
        total_education,
        total_messages,
        unread_messages,
    })
}
