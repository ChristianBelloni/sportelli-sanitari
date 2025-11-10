use sqlx::{PgPool, prelude::*};

#[derive(FromRow)]
pub struct DBGroup {
    pub group_id: i32,
    pub name: String,
}

impl DBGroup {
    const SUPERUSER: &str = "superuser";

    pub async fn insert_superuser_group(db: &PgPool) -> sqlx::Result<()> {
        if Self::get_superuser_group(db).await.is_err() {
            sqlx::query("INSERT INTO groups (name) VALUES ($1)")
                .bind(Self::SUPERUSER)
                .execute(db)
                .await?;
        }
        Ok(())
    }

    pub async fn get_superuser_group(db: &PgPool) -> sqlx::Result<Self> {
        sqlx::query_as("SELECT * FROM groups WHERE name = $1;")
            .bind(Self::SUPERUSER)
            .fetch_one(db)
            .await
    }

    pub async fn get_by_id(id: i32, db: &PgPool) -> sqlx::Result<Option<Self>> {
        sqlx::query_as("SELECT * FROM groups WHERE group_id = $1;")
            .bind(id)
            .fetch_optional(db)
            .await
    }

    pub async fn get_by_name(name: &str, db: &PgPool) -> sqlx::Result<Option<Self>> {
        sqlx::query_as("SELECT * FROM groups WHERE name = $1;")
            .bind(name)
            .fetch_optional(db)
            .await
    }
}
