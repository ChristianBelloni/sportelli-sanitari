use sqlx::{PgPool, prelude::*};

use crate::db::{group::DBGroup, user::DBUser};

pub mod group;
mod migrations;
pub mod user;

pub async fn pool(str: &str, superuser_password: &str) -> sqlx::Result<PgPool> {
    let db = PgPool::connect(str).await?;

    if cfg!(debug_assertions) {
        migrations::down(&db).await?;
    }
    migrations::up(&db).await?;

    if let Err(error) = db
        .execute("INSERT INTO groups (name) VALUES (\'superuser\')")
        .await
    {
        tracing::error!(%error);
    }

    let super_user_group = DBGroup::get_by_name("superuser", &db).await?.unwrap();

    let hash = password_auth::generate_hash(superuser_password);

    if let Err(error) =
        DBUser::insert_user(super_user_group.group_id, "superuser".into(), hash, &db).await
    {
        tracing::error!(%error);
    }

    Ok(db)
}
