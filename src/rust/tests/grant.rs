use grant::{Ability, Grant, MemoryStore, Role as RoleContract, Scope};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Permission {
    EditPosts,
    DeletePosts,
    ViewReports,
}

impl Ability for Permission {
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
enum Role {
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
                let mut p = vec![Permission::EditPosts, Permission::DeletePosts];
                p.extend(Self::Viewer.permissions());
                p
            }
            Self::Viewer => vec![Permission::ViewReports],
        }
    }
}

fn grant() -> Grant<Role, MemoryStore> {
    Grant::new(MemoryStore::new())
}

#[test]
fn grant_and_revoke() {
    let mut g = grant();
    g.grant("1", Role::Editor, None).unwrap();
    g.grant("1", Role::Editor, None).unwrap();

    assert_eq!(g.store().len(), 1);
    assert!(g.has_role("1", Role::Editor, None).unwrap());
    assert!(g.can("1", Permission::EditPosts, None).unwrap());
    assert!(g.can("1", Permission::ViewReports, None).unwrap());
    assert!(!g.can("2", Permission::EditPosts, None).unwrap());

    g.revoke("1", Role::Editor, None).unwrap();
    assert!(!g.has_role("1", Role::Editor, None).unwrap());
    assert!(!g.can("1", Permission::EditPosts, None).unwrap());
}

#[test]
fn permissions_are_unique() {
    let mut g = grant();
    g.grant("1", Role::Editor, None).unwrap();
    g.grant("1", Role::Viewer, None).unwrap();

    assert_eq!(
        g.permissions("1", None).unwrap(),
        vec![
            Permission::EditPosts,
            Permission::DeletePosts,
            Permission::ViewReports
        ]
    );
}

#[test]
fn sync_roles_replaces_only_that_scope() {
    let team = Scope::new("team", 7);
    let mut g = grant();
    g.grant("1", Role::Admin, None).unwrap();
    g.grant("1", Role::Editor, Some(&team)).unwrap();

    g.sync_roles("1", [Role::Viewer, Role::Viewer], Some(&team))
        .unwrap();

    assert_eq!(g.roles("1", Some(&team)).unwrap(), vec![Role::Viewer]);
    assert_eq!(g.roles("1", None).unwrap(), vec![Role::Admin]);
}

#[test]
fn scoped_roles_do_not_leak() {
    let team = Scope::new("team", 1);
    let other = Scope::new("team", 2);
    let mut g = grant();
    g.grant("1", Role::Editor, Some(&team)).unwrap();

    assert!(g.can("1", Permission::EditPosts, Some(&team)).unwrap());
    assert!(!g.can("1", Permission::EditPosts, Some(&other)).unwrap());
    assert!(!g.can("1", Permission::EditPosts, None).unwrap());
    assert!(!g.has_role("1", Role::Editor, None).unwrap());
}

#[test]
fn global_roles_apply_inside_scopes() {
    let team = Scope::new("team", 1);
    let mut g = grant();
    g.grant("1", Role::Viewer, None).unwrap();

    assert!(g.can("1", Permission::ViewReports, Some(&team)).unwrap());
}

#[test]
fn super_admin_passes_everything() {
    let mut g = grant().with_super_admin(Role::Admin);
    g.grant("1", Role::Admin, None).unwrap();

    assert!(g.can("1", Permission::DeletePosts, None).unwrap());
    assert!(!g.can("2", Permission::DeletePosts, None).unwrap());
}

#[test]
fn authorize_returns_denied_message() {
    let g = grant();
    let denied = g
        .authorize("1", Permission::EditPosts, None)
        .unwrap()
        .unwrap_err();

    assert_eq!(denied.ability, "edit-posts");
    assert_eq!(denied.to_string(), "You may not edit-posts.");
}

#[test]
fn unknown_role_values_are_ignored() {
    let mut g = grant();
    g.grant("1", Role::Viewer, None).unwrap();
    let mut store = g.store().clone();
    grant::Store::insert(
        &mut store,
        grant::Assignment {
            user_id: "1".into(),
            role: "ghost".into(),
            scope: None,
        },
    )
    .unwrap();
    let g = Grant::<Role, _>::new(store);

    assert_eq!(g.roles("1", None).unwrap(), vec![Role::Viewer]);
}
