//! Grant: minimal enum-first roles and permissions.
//!
//! Permissions and roles are plain Rust enums. Only role assignments are
//! stored, through the [`Store`] trait. Checks go through [`Grant::can`] /
//! [`Grant::authorize`], which a framework adapter can wire into its gate.

use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;

mod memory;
pub use memory::MemoryStore;

/// A permission. Implement on a fieldless enum; `value()` is the ability name.
pub trait Ability: Copy + Eq + Hash + fmt::Debug {
    fn value(&self) -> &'static str;

    fn denied_message(&self) -> String {
        "This action is unauthorized.".to_string()
    }
}

/// A role. Implement on a fieldless enum and list the permissions it holds.
pub trait Role: Copy + Eq + Hash + fmt::Debug + Sized {
    type Permission: Ability;

    fn value(&self) -> &'static str;
    fn from_value(value: &str) -> Option<Self>;
    fn permissions(&self) -> Vec<Self::Permission>;
}

/// The model a role is scoped to (PHP's `scopeable_type` / `scopeable_id`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Scope {
    pub kind: String,
    pub id: String,
}

impl Scope {
    pub fn new(kind: impl Into<String>, id: impl ToString) -> Self {
        Self {
            kind: kind.into(),
            id: id.to_string(),
        }
    }
}

/// One row of the `role_assignments` table.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Assignment {
    pub user_id: String,
    pub role: String,
    pub scope: Option<Scope>,
}

/// Persists role assignments. Implement for your database.
pub trait Store {
    type Error: std::error::Error;

    fn assignments(&self, user_id: &str) -> Result<Vec<Assignment>, Self::Error>;
    /// Insert if absent (idempotent).
    fn insert(&mut self, assignment: Assignment) -> Result<(), Self::Error>;
    fn delete(&mut self, assignment: &Assignment) -> Result<(), Self::Error>;
}

/// Returned by [`Grant::authorize`] when a check fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Denied {
    pub ability: &'static str,
    pub message: String,
}

impl fmt::Display for Denied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Denied {}

pub struct Grant<R: Role, S: Store> {
    store: S,
    super_admin: Option<R>,
}

impl<R: Role, S: Store> Grant<R, S> {
    pub fn new(store: S) -> Self {
        Self {
            store,
            super_admin: None,
        }
    }

    /// Users holding this (unscoped) role pass every check.
    pub fn with_super_admin(mut self, role: R) -> Self {
        self.super_admin = Some(role);
        self
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn grant(&mut self, user_id: &str, role: R, on: Option<&Scope>) -> Result<(), S::Error> {
        self.store.insert(row(user_id, role, on))
    }

    pub fn revoke(&mut self, user_id: &str, role: R, on: Option<&Scope>) -> Result<(), S::Error> {
        self.store.delete(&row(user_id, role, on))
    }

    /// Make `roles` the exact set of roles the user holds in this scope.
    pub fn sync_roles(
        &mut self,
        user_id: &str,
        roles: impl IntoIterator<Item = R>,
        on: Option<&Scope>,
    ) -> Result<(), S::Error> {
        let wanted: HashSet<&'static str> = roles.into_iter().map(|r| r.value()).collect();

        for existing in self.store.assignments(user_id)? {
            if existing.scope.as_ref() == on && !wanted.contains(existing.role.as_str()) {
                self.store.delete(&existing)?;
            }
        }

        for role in wanted {
            self.store.insert(Assignment {
                user_id: user_id.to_string(),
                role: role.to_string(),
                scope: on.cloned(),
            })?;
        }

        Ok(())
    }

    pub fn has_role(&self, user_id: &str, role: R, on: Option<&Scope>) -> Result<bool, S::Error> {
        Ok(self.roles(user_id, on)?.contains(&role))
    }

    /// Roles held exactly in this scope (`None` = unscoped). Unknown values are skipped.
    pub fn roles(&self, user_id: &str, on: Option<&Scope>) -> Result<Vec<R>, S::Error> {
        let mut seen = HashSet::new();

        Ok(self
            .store
            .assignments(user_id)?
            .into_iter()
            .filter(|a| a.scope.as_ref() == on)
            .filter_map(|a| R::from_value(&a.role))
            .filter(|r| seen.insert(*r))
            .collect())
    }

    /// Unscoped permissions, plus the scope's permissions when `on` is given.
    pub fn permissions(
        &self,
        user_id: &str,
        on: Option<&Scope>,
    ) -> Result<Vec<R::Permission>, S::Error> {
        let mut roles = self.roles(user_id, None)?;
        if on.is_some() {
            roles.extend(self.roles(user_id, on)?);
        }

        let mut seen = HashSet::new();

        Ok(roles
            .iter()
            .flat_map(|r| r.permissions())
            .filter(|p| seen.insert(*p))
            .collect())
    }

    pub fn can(
        &self,
        user_id: &str,
        permission: R::Permission,
        on: Option<&Scope>,
    ) -> Result<bool, S::Error> {
        if let Some(admin) = self.super_admin {
            if self.has_role(user_id, admin, None)? {
                return Ok(true);
            }
        }

        Ok(self.permissions(user_id, on)?.contains(&permission))
    }

    /// Like [`can`](Self::can), but returns the permission's denied message on failure.
    pub fn authorize(
        &self,
        user_id: &str,
        permission: R::Permission,
        on: Option<&Scope>,
    ) -> Result<Result<(), Denied>, S::Error> {
        Ok(if self.can(user_id, permission, on)? {
            Ok(())
        } else {
            Err(Denied {
                ability: permission.value(),
                message: permission.denied_message(),
            })
        })
    }
}

fn row<R: Role>(user_id: &str, role: R, on: Option<&Scope>) -> Assignment {
    Assignment {
        user_id: user_id.to_string(),
        role: role.value().to_string(),
        scope: on.cloned(),
    }
}
