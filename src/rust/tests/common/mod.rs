#![allow(dead_code)]

use grant::{Ability, GrantServiceProvider, Role as RoleContract, Scope};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Permission {
    EditPosts,
    DeletePosts,
    ViewReports,
}

impl Ability for Permission {
    type Role = Role;

    fn value(&self) -> &'static str {
        match self {
            Self::EditPosts => "edit-posts",
            Self::DeletePosts => "delete-posts",
            Self::ViewReports => "view-reports",
        }
    }

    fn denied_message(&self) -> String {
        format!("You may not {}.", self.value())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Admin,
    Editor,
    Viewer,
}

impl RoleContract for Role {
    type Permission = Permission;

    fn value(&self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Editor => "editor",
            Self::Viewer => "viewer",
        }
    }

    fn from_value(value: &str) -> Option<Self> {
        match value {
            "admin" => Some(Self::Admin),
            "editor" => Some(Self::Editor),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    fn permissions(&self) -> Vec<Permission> {
        match self {
            Self::Admin => vec![],
            Self::Editor => {
                let mut permissions = vec![Permission::EditPosts, Permission::DeletePosts];
                permissions.extend(Self::Viewer.permissions());
                permissions
            }
            Self::Viewer => vec![Permission::ViewReports],
        }
    }

    fn super_admin() -> Option<Self> {
        Some(Self::Admin)
    }
}

#[derive(Clone, Debug)]
pub struct User {
    pub id: i64,
}

impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

pub fn user(id: i64) -> User {
    User { id }
}

pub fn team(id: i64) -> Scope {
    Scope::new("App\\Models\\Team", id)
}

laravel::db::migrations!(fn test_migrations = "tests/database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
        ])
        .with_providers(|providers| {
            providers.add(GrantServiceProvider);
        })
        .with_migrations(test_migrations())
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}
