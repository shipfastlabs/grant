use std::collections::HashSet;

use laravel::db;

use crate::{GrantConfig, Role, Scope};

pub(crate) async fn insert(
    user_id: i64,
    role: &'static str,
    scope: Option<Scope>,
) -> laravel::Result<()> {
    if values(user_id, scope.as_ref())
        .await?
        .iter()
        .any(|value| value == role)
    {
        return Ok(());
    }

    match scope {
        Some(scope) => {
            let (kind, id) = (scope.kind, scope.id);
            db::query!(
                "INSERT INTO role_assignments (user_id, role, scopeable_type, scopeable_id) VALUES ({user_id}, {role}, {kind}, {id})"
            )
            .insert()
            .await?;
        }
        None => {
            db::query!("INSERT INTO role_assignments (user_id, role) VALUES ({user_id}, {role})")
                .insert()
                .await?;
        }
    }

    Ok(())
}

pub(crate) async fn delete(
    user_id: i64,
    roles: Vec<String>,
    scope: Option<Scope>,
) -> laravel::Result<()> {
    if roles.is_empty() {
        return Ok(());
    }

    match scope {
        Some(scope) => {
            let (kind, id) = (scope.kind, scope.id);
            db::query!(
                "DELETE FROM role_assignments WHERE user_id = {user_id} AND scopeable_type = {kind} AND scopeable_id = {id} AND role IN ({...roles})"
            )
            .delete()
            .await?;
        }
        None => {
            db::query!(
                "DELETE FROM role_assignments WHERE user_id = {user_id} AND scopeable_type IS NULL AND scopeable_id IS NULL AND role IN ({...roles})"
            )
            .delete()
            .await?;
        }
    }

    Ok(())
}

pub(crate) async fn sync(
    user_id: i64,
    wanted: Vec<&'static str>,
    scope: Option<Scope>,
) -> laravel::Result<()> {
    let wanted: HashSet<&'static str> = wanted.into_iter().collect();
    let stale = values(user_id, scope.as_ref())
        .await?
        .into_iter()
        .filter(|value| !wanted.contains(value.as_str()))
        .collect();

    delete(user_id, stale, scope.clone()).await?;

    for role in wanted {
        insert(user_id, role, scope.clone()).await?;
    }

    Ok(())
}

pub(crate) async fn roles<R: Role>(user_id: i64, scope: Option<Scope>) -> laravel::Result<Vec<R>> {
    let mut seen = HashSet::new();

    Ok(values(user_id, scope.as_ref())
        .await?
        .iter()
        .filter_map(|value| R::from_value(value))
        .filter(|role| seen.insert(*role))
        .collect())
}

pub(crate) async fn permissions<R: Role>(
    user_id: i64,
    scope: Option<Scope>,
) -> laravel::Result<Vec<R::Permission>> {
    let mut held = roles::<R>(user_id, None).await?;

    if scope.is_some() {
        held.extend(roles::<R>(user_id, scope).await?);
    }

    let mut seen = HashSet::new();

    Ok(held
        .iter()
        .flat_map(|role| role.permissions())
        .filter(|permission| seen.insert(*permission))
        .collect())
}

pub(crate) async fn can<R: Role>(
    user_id: i64,
    permission: R::Permission,
    scope: Option<Scope>,
) -> laravel::Result<bool> {
    if let Some(admin) = super_admin::<R>()
        && roles::<R>(user_id, None).await?.contains(&admin)
    {
        return Ok(true);
    }

    Ok(permissions::<R>(user_id, scope)
        .await?
        .contains(&permission))
}

async fn values(user_id: i64, scope: Option<&Scope>) -> laravel::Result<Vec<String>> {
    let rows = match scope {
        Some(scope) => {
            let (kind, id) = (&scope.kind, scope.id);
            db::query!(
                "SELECT role FROM role_assignments WHERE user_id = {user_id} AND scopeable_type = {kind} AND scopeable_id = {id} ORDER BY id"
            )
            .select()
            .await?
        }
        None => {
            db::query!(
                "SELECT role FROM role_assignments WHERE user_id = {user_id} AND scopeable_type IS NULL AND scopeable_id IS NULL ORDER BY id"
            )
            .select()
            .await?
        }
    };

    rows.iter()
        .map(|row| row.try_get::<String>("role"))
        .collect()
}

fn super_admin<R: Role>() -> Option<R> {
    laravel::config()
        .section::<GrantConfig>()
        .super_admin
        .as_deref()
        .and_then(R::from_value)
}
