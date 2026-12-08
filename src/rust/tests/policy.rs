mod common;

use common::{Permission, Role, User, user};
use grant::HasRoles;
use laravel::auth::{Access, Authorizable, policy};
use laravel::testing::prelude::*;

#[derive(Debug)]
pub struct Post {
    pub user_id: i64,
}

#[derive(Debug)]
pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub async fn update(user: &User, post: &Post) -> laravel::Result<Access> {
        if post.user_id != user.id {
            return Ok(Access::deny("You do not own this post."));
        }

        user.access(Permission::EditPosts).await
    }
}

#[laravel::test(app = common::create)]
async fn policies_check_grant_permissions(_app: Application) -> laravel::Result<()> {
    let editor = user(1);
    let viewer = user(2);
    editor.grant(Role::Editor).await?;
    viewer.grant(Role::Viewer).await?;

    assert!(editor.can(PostPolicy::update, &Post { user_id: 1 }).await?);
    assert!(!editor.can(PostPolicy::update, &Post { user_id: 2 }).await?);
    assert!(!viewer.can(PostPolicy::update, &Post { user_id: 2 }).await?);

    Ok(())
}
