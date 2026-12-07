use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;

mod memory;
pub use memory::MemoryStore;

pub trait Ability: Copy + Eq + Hash + fmt::Debug {
    fn value(&self) -> &'static str;

    fn denied_message(&self) -> String {
        "This action is unauthorized.".to_string()
    }
}

pub trait Role: Copy + Eq + Hash + fmt::Debug + Sized {
    type Permission: Ability;

    fn value(&self) -> &'static str;
    fn from_value(value: &str) -> Option<Self>;
    fn permissions(&self) -> Vec<Self::Permission>;
}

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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Assignment {
    pub user_id: String,
    pub role: String,
    pub scope: Option<Scope>,
}

pub trait Store {
    type Error: std::error::Error;

    fn assignments(&self, user_id: &str) -> Result<Vec<Assignment>, Self::Error>;
    fn insert(&mut self, assignment: Assignment) -> Result<(), Self::Error>;
    fn delete(&mut self, assignment: &Assignment) -> Result<(), Self::Error>;
}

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
