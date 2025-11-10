use sqlx::{PgPool, prelude::*};

pub async fn up(connection: &PgPool) -> sqlx::Result<()> {
    tracing::info!("running up_0001");
    up_0001(connection).await?;
    Ok(())
}

pub async fn down(connection: &PgPool) -> sqlx::Result<()> {
    tracing::info!("running down_0001");
    down_0001(connection).await?;
    Ok(())
}

async fn up_0001(connection: &PgPool) -> sqlx::Result<()> {
    connection
        .execute(
            "CREATE TABLE IF NOT EXISTS groups (
        group_id INT GENERATED ALWAYS AS IDENTITY,
        name VARCHAR(255) NOT NULL UNIQUE,
        PRIMARY KEY(group_id)
    );",
        )
        .await?;

    connection
        .execute(
            "CREATE TABLE IF NOT EXISTS users (
        user_id INT GENERATED ALWAYS AS IDENTITY,
        group_id INT,
        username VARCHAR(255) NOT NULL UNIQUE,
        password_hash VARCHAR(255) NOT NULL UNIQUE,
        PRIMARY KEY(user_id),
        CONSTRAINT fk_group
            FOREIGN KEY(group_id)
                REFERENCES groups(group_id)
    );",
        )
        .await?;

    Ok(())
}

async fn down_0001(connection: &PgPool) -> sqlx::Result<()> {
    connection.execute("DROP TABLE IF EXISTS users;").await?;
    connection.execute("DROP TABLE IF EXISTS groups;").await?;
    Ok(())
}
