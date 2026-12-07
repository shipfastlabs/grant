mod common;

use common::{Permission, Role, team, user};
use grant::HasRoles;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn granting_is_idempotent_and_revoking_removes_the_role(
    _app: Application,
) -> laravel::Result<()> {
    let editor = user(1);

    editor.grant(Role::Editor).await?;
    editor.grant(Role::Editor).await?;

    let count = db::query!("SELECT COUNT(*) FROM role_assignments")
        .scalar::<i64>()
        .await?;
    assert_eq!(count, Some(1));
    assert!(editor.has_role(Role::Editor).await?);
    assert!(editor.has_permission(Permission::EditPosts).await?);
    assert!(editor.has_permission(Permission::ViewReports).await?);
    assert!(!user(2).has_permission(Permission::EditPosts).await?);

    editor.revoke(Role::Editor).await?;

    assert!(!editor.has_role(Role::Editor).await?);
    assert!(!editor.has_permission(Permission::EditPosts).await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn permissions_are_unique_and_in_order(_app: Application) -> laravel::Result<()> {
    let editor = user(1);
    editor.grant(Role::Editor).await?;
    editor.grant(Role::Viewer).await?;

    assert_eq!(
        editor.permissions::<Role>().await?,
        vec![
            Permission::EditPosts,
            Permission::DeletePosts,
            Permission::ViewReports
        ]
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn syncing_replaces_only_that_scope(_app: Application) -> laravel::Result<()> {
    let member = user(1);
    member.grant(Role::Admin).await?;
    member.grant_on(Role::Editor, team(7)).await?;

    member
        .sync_roles_on([Role::Viewer, Role::Viewer], team(7))
        .await?;

    assert_eq!(member.roles_on::<Role>(team(7)).await?, vec![Role::Viewer]);
    assert_eq!(member.roles::<Role>().await?, vec![Role::Admin]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn scoped_roles_do_not_leak(_app: Application) -> laravel::Result<()> {
    let member = user(1);
    member.grant_on(Role::Editor, team(1)).await?;

    assert!(
        member
            .has_permission_on(Permission::EditPosts, team(1))
            .await?
    );
    assert!(
        !member
            .has_permission_on(Permission::EditPosts, team(2))
            .await?
    );
    assert!(!member.has_permission(Permission::EditPosts).await?);
    assert!(!member.has_role(Role::Editor).await?);
    assert!(member.has_role_on(Role::Editor, team(1)).await?);

    member.revoke_on(Role::Editor, team(1)).await?;

    assert!(!member.has_role_on(Role::Editor, team(1)).await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn global_roles_apply_inside_scopes(_app: Application) -> laravel::Result<()> {
    let viewer = user(1);
    viewer.grant(Role::Viewer).await?;

    assert!(
        viewer
            .has_permission_on(Permission::ViewReports, team(1))
            .await?
    );

    Ok(())
}

fn with_super_admin() -> Application {
    common::configure()
        .with_envs([("GRANT_SUPER_ADMIN", "admin")])
        .create()
}

#[laravel::test(app = common::create)]
async fn the_package_migrations_run(app: Application) {
    app.assert_database_empty("role_assignments").await;
}

#[laravel::test(app = common::create)]
async fn there_is_no_super_admin_by_default(_app: Application) -> laravel::Result<()> {
    let admin = user(1);
    admin.grant(Role::Admin).await?;

    assert!(!admin.has_permission(Permission::DeletePosts).await?);

    Ok(())
}

#[laravel::test(app = with_super_admin)]
async fn the_super_admin_passes_every_check(_app: Application) -> laravel::Result<()> {
    let admin = user(1);
    admin.grant(Role::Admin).await?;
    user(2).grant_on(Role::Admin, team(1)).await?;

    assert!(admin.has_permission(Permission::DeletePosts).await?);
    assert!(!user(2).has_permission(Permission::DeletePosts).await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn access_carries_the_denied_message(_app: Application) -> laravel::Result<()> {
    let editor = user(1);
    editor.grant(Role::Editor).await?;

    assert!(editor.access(Permission::EditPosts).await?.allowed());
    assert!(!user(2).access(Permission::EditPosts).await?.allowed());
    assert_eq!(
        user(2).access(Permission::EditPosts).await?,
        laravel::auth::Access::deny("You may not edit-posts.")
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn unknown_stored_roles_are_ignored(_app: Application) -> laravel::Result<()> {
    let viewer = user(1);
    viewer.grant(Role::Viewer).await?;
    db::query!("INSERT INTO role_assignments (user_id, role) VALUES (1, 'ghost')")
        .insert()
        .await?;

    assert_eq!(viewer.roles::<Role>().await?, vec![Role::Viewer]);

    Ok(())
}
