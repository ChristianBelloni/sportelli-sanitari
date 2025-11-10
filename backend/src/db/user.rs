use sqlx::PgPool;

#[derive(sqlx::FromRow, Debug, Clone)]
pub struct DBUser {
    pub user_id: i32,
    pub group_id: i32,
    pub username: String,
    pub password_hash: String,
}

impl DBUser {
    pub async fn get_by_id(id: i32, connection: &PgPool) -> sqlx::Result<Option<Self>> {
        sqlx::query_as("SELECT * FROM users WHERE user_id = $1;")
            .bind(id)
            .fetch_optional(connection)
            .await
    }

    pub async fn get_by_username(
        username: &str,
        connection: &PgPool,
    ) -> sqlx::Result<Option<Self>> {
        sqlx::query_as("SELECT * FROM users WHERE username = $1;")
            .bind(username)
            .fetch_optional(connection)
            .await
    }

    pub async fn insert_user(
        group_id: i32,
        username: String,
        password_hash: String,
        connection: &PgPool,
    ) -> sqlx::Result<()> {
        sqlx::query("INSERT INTO users (group_id, username, password_hash) VALUES ($1, $2, $3);")
            .bind(group_id)
            .bind(username)
            .bind(password_hash)
            .execute(connection)
            .await?;
        Ok(())
    }
}
