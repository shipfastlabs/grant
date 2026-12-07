mod assignments;
mod has_roles;
mod provider;

use std::fmt::Debug;
use std::hash::Hash;

pub use has_roles::HasRoles;
pub use provider::GrantServiceProvider;

pub trait Ability: Copy + Eq + Hash + Debug + Send + Sync + 'static {
    type Role: Role<Permission = Self>;

    fn value(&self) -> &'static str;

    fn denied_message(&self) -> String {
        "This action is unauthorized.".to_string()
    }
}

pub trait Role: Copy + Eq + Hash + Debug + Send + Sync + Sized + 'static {
    type Permission: Ability<Role = Self>;

    fn value(&self) -> &'static str;

    fn from_value(value: &str) -> Option<Self>;

    fn permissions(&self) -> Vec<Self::Permission>;

    fn super_admin() -> Option<Self> {
        None
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Scope {
    pub kind: String,
    pub id: i64,
}

impl Scope {
    pub fn new(kind: impl Into<String>, id: i64) -> Self {
        Self {
            kind: kind.into(),
            id,
        }
    }
}

impl From<&Scope> for Scope {
    fn from(scope: &Scope) -> Self {
        scope.clone()
    }
}
