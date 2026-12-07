use std::future::Future;

use laravel::auth::{Access, Authenticatable};

use crate::{Ability, Role, Scope, assignments};

pub trait HasRoles {
    fn role_owner_id(&self) -> i64;

    fn grant<R: Role>(&self, role: R) -> impl Future<Output = laravel::Result<()>> + Send {
        assignments::insert(self.role_owner_id(), role.value(), None)
    }

    fn grant_on<R: Role>(
        &self,
        role: R,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        assignments::insert(self.role_owner_id(), role.value(), Some(on.into()))
    }

    fn revoke<R: Role>(&self, role: R) -> impl Future<Output = laravel::Result<()>> + Send {
        assignments::delete(self.role_owner_id(), vec![role.value().to_string()], None)
    }

    fn revoke_on<R: Role>(
        &self,
        role: R,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        assignments::delete(
            self.role_owner_id(),
            vec![role.value().to_string()],
            Some(on.into()),
        )
    }

    fn sync_roles<R: Role>(
        &self,
        roles: impl IntoIterator<Item = R>,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        assignments::sync(
            self.role_owner_id(),
            roles.into_iter().map(|role| role.value()).collect(),
            None,
        )
    }

    fn sync_roles_on<R: Role>(
        &self,
        roles: impl IntoIterator<Item = R>,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        assignments::sync(
            self.role_owner_id(),
            roles.into_iter().map(|role| role.value()).collect(),
            Some(on.into()),
        )
    }

    fn has_role<R: Role>(&self, role: R) -> impl Future<Output = laravel::Result<bool>> + Send {
        let roles = assignments::roles::<R>(self.role_owner_id(), None);

        async move { Ok(roles.await?.contains(&role)) }
    }

    fn has_role_on<R: Role>(
        &self,
        role: R,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        let roles = assignments::roles::<R>(self.role_owner_id(), Some(on.into()));

        async move { Ok(roles.await?.contains(&role)) }
    }

    fn roles<R: Role>(&self) -> impl Future<Output = laravel::Result<Vec<R>>> + Send {
        assignments::roles::<R>(self.role_owner_id(), None)
    }

    fn roles_on<R: Role>(
        &self,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<Vec<R>>> + Send {
        assignments::roles::<R>(self.role_owner_id(), Some(on.into()))
    }

    fn permissions<R: Role>(
        &self,
    ) -> impl Future<Output = laravel::Result<Vec<R::Permission>>> + Send {
        assignments::permissions::<R>(self.role_owner_id(), None)
    }

    fn permissions_on<R: Role>(
        &self,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<Vec<R::Permission>>> + Send {
        assignments::permissions::<R>(self.role_owner_id(), Some(on.into()))
    }

    fn has_permission<P: Ability>(
        &self,
        permission: P,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        assignments::can::<P::Role>(self.role_owner_id(), permission, None)
    }

    fn has_permission_on<P: Ability>(
        &self,
        permission: P,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        assignments::can::<P::Role>(self.role_owner_id(), permission, Some(on.into()))
    }

    fn access<P: Ability>(
        &self,
        permission: P,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        let allowed = self.has_permission(permission);

        async move { Ok(access(allowed.await?, permission)) }
    }

    fn access_on<P: Ability>(
        &self,
        permission: P,
        on: impl Into<Scope>,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        let allowed = self.has_permission_on(permission, on);

        async move { Ok(access(allowed.await?, permission)) }
    }
}

impl<T: Authenticatable<Id = i64>> HasRoles for T {
    fn role_owner_id(&self) -> i64 {
        self.auth_id()
    }
}

fn access<P: Ability>(allowed: bool, permission: P) -> Access {
    if allowed {
        Access::allow()
    } else {
        Access::deny(permission.denied_message())
    }
}
