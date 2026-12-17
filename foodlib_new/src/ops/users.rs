use crate::types::ids::{GroupId, UserId};
use crate::{
    entities::user::*,
    error::{Error, Result},
};
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;
use time::OffsetDateTime;

#[derive(Clone, Debug)]
pub struct UserOps {
    pool: Arc<PgPool>,
}

impl UserOps {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    pub async fn create_user(&self, user: NewUser) -> Result<User> {
        let row = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (username, email, password_hash, is_admin, created_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id as "id: UserId", username, email, password_hash, is_admin, created_at
            "#,
            user.username,
            user.email,
            user.password_hash,
            user.is_admin,
            user.created_at
        )
        .fetch_one(&*self.pool)
        .await?;

        Ok(row)
    }

    pub async fn update_user(&self, user: User) -> Result<User> {
        let row = sqlx::query_as!(
            User,
            r#"
            UPDATE users
            SET username = $1, email = $2, password_hash = $3, is_admin = $4
            WHERE id = $5
            RETURNING id as "id: UserId", username, email, password_hash, is_admin, created_at
            "#,
            user.username,
            user.email,
            user.password_hash,
            user.is_admin,
            user.id.get()
        )
        .fetch_one(&*self.pool)
        .await?;

        Ok(row)
    }

    pub async fn update_password(&self, id: UserId, password: String) -> Result<User> {
        let password_hash = bcrypt::hash(password, 12)?;

        let user = sqlx::query_as!(
            User,
            r#"
            UPDATE users SET password_hash = $1
            WHERE id = $2
            RETURNING id as "id: UserId", username, email, password_hash, is_admin, created_at
            "#,
            password_hash,
            id.get()
        )
        .fetch_one(&*self.pool)
        .await?;

        Ok(user)
    }

    pub async fn delete_user(&self, id: UserId) -> Result<()> {
        sqlx::query!(r#"DELETE FROM users WHERE id = $1"#, id.get())
            .execute(&*self.pool)
            .await?;

        Ok(())
    }

    /// Deletes a user and their personal group, plus all their group memberships.
    /// Refuses if the user's personal group still owns any recipes, ingredients,
    /// inventories, or events.
    pub async fn delete_user_cascade(&self, id: UserId) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        let personal_group_id = sqlx::query_scalar!(
            r#"
            SELECT g.id
            FROM user_groups ug
            JOIN groups g ON g.id = ug.group_id
            WHERE ug.user_id = $1 AND g.is_personal = TRUE
            "#,
            id.get()
        )
        .fetch_optional(&mut *tx)
        .await?;

        if let Some(group_id) = personal_group_id {
            let owned_count = sqlx::query_scalar!(
                r#"
                SELECT
                    (SELECT COUNT(*) FROM recipes WHERE group_id = $1)
                  + (SELECT COUNT(*) FROM ingredients WHERE group_id = $1)
                  + (SELECT COUNT(*) FROM inventories WHERE group_id = $1)
                  + (SELECT COUNT(*) FROM events WHERE group_id = $1)
                "#,
                group_id
            )
            .fetch_one(&mut *tx)
            .await?
            .unwrap_or(0);

            if owned_count > 0 {
                return Err(Error::Conflict {
                    message: format!(
                        "Cannot delete user: their personal group still owns {owned_count} entities. \
                         Reassign or delete them first."
                    ),
                });
            }
        }
        sqlx::query!(
            r#"
            DELETE FROM user_groups
                   WHERE user_id = $1
           "#,
            id.get()
        )
        .execute(&mut *tx)
        .await?;

        if let Some(group_id) = personal_group_id {
            sqlx::query!(r#"DELETE FROM groups WHERE id = $1"#, group_id)
                .execute(&mut *tx)
                .await?;
        }

        sqlx::query!(r#"DELETE FROM users WHERE id = $1"#, id.get())
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn get_user(&self, id: UserId) -> Result<User> {
        let row = sqlx::query_as!(
            User,
            r#"
            SELECT id as "id: UserId", username, email, password_hash, is_admin, created_at
            FROM users
            WHERE id = $1
            "#,
            id.get()
        )
        .fetch_optional(&*self.pool)
        .await?;

        row.ok_or(Error::UserNotFound {
            name: id.to_string(),
        })
    }

    pub async fn get_user_by_string_reference(&self, reference: String) -> Option<User> {
        // `id = NULL` matches nothing, so a non-numeric reference only
        // matches by username or email.
        let id = reference.parse::<i64>().ok();

        sqlx::query_as!(
            User,
            r#"
            SELECT id as "id: UserId", username, email, password_hash, is_admin, created_at
            FROM users
            WHERE id = $1 OR username = $2 OR email = $2
            "#,
            id,
            reference
        )
        .fetch_one(&*self.pool)
        .await
        .ok()
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>> {
        let rows = sqlx::query_as!(
            User,
            r#"
            SELECT id as "id: UserId", username, email, password_hash, is_admin, created_at
            FROM users
            ORDER BY username
            "#
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows)
    }

    /// Creates a user and their personal group atomically.
    pub async fn create_user_with_personal_group(&self, user: NewUser) -> Result<(User, Group)> {
        let mut tx = self.pool.begin().await?;

        let created = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (username, email, password_hash, is_admin, created_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id as "id: UserId", username, email, password_hash, is_admin, created_at
            "#,
            user.username,
            user.email,
            user.password_hash,
            user.is_admin,
            user.created_at
        )
        .fetch_one(&mut *tx)
        .await?;

        let group = sqlx::query_as!(
            Group,
            r#"
            INSERT INTO groups (name, is_personal)
            VALUES ($1, TRUE)
            RETURNING id as "id: GroupId", name, is_personal
            "#,
            created.username
        )
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO user_groups (user_id, group_id)
            VALUES ($1, $2)
            "#,
            created.id.get(),
            group.id.get()
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok((created, group))
    }

    pub async fn create_group(&self, name: &str) -> Result<Group> {
        let row = sqlx::query_as!(
            Group,
            r#"
            INSERT INTO groups (name, is_personal)
            VALUES ($1, FALSE)
            RETURNING id as "id: GroupId", name, is_personal
            "#,
            name
        )
        .fetch_one(&*self.pool)
        .await?;

        Ok(row)
    }

    pub async fn add_user_to_group(&self, user_id: UserId, group_id: GroupId) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO user_groups (user_id, group_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#,
            user_id.get(),
            group_id.get()
        )
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    /// Removes a user from a group.
    pub async fn remove_user_from_group(&self, user_id: UserId, group_id: GroupId) -> Result<()> {
        sqlx::query!(
            r#"
            DELETE FROM user_groups
            WHERE user_id = $1 AND group_id = $2
            "#,
            user_id.get(),
            group_id.get()
        )
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_user_groups(&self, user_id: UserId) -> Result<Vec<Group>> {
        let rows = sqlx::query_as!(
            Group,
            r#"
            SELECT DISTINCT g.id as "id: GroupId", g.name, g.is_personal
            FROM user_groups ugr
            JOIN groups g ON ugr.group_id = g.id
            WHERE ugr.user_id = $1
            ORDER BY g.is_personal DESC, g.name
            "#,
            user_id.get()
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn get_personal_group(&self, user_id: UserId) -> Result<Group> {
        sqlx::query_as!(
            Group,
            r#"
            SELECT g.id, g.name, g.is_personal
            FROM user_groups ug
            JOIN groups g ON ug.group_id = g.id
            WHERE ug.user_id = $1 AND g.is_personal = TRUE
            "#,
            user_id.get()
        )
        .fetch_optional(&*self.pool)
        .await?
        .ok_or(Error::NotFound {
            entity: "personal group",
            id: user_id.to_string(),
        })
    }

    pub async fn get_group(&self, id: GroupId) -> Result<Group> {
        let row = sqlx::query_as!(
            Group,
            r#"SELECT id as "id: GroupId", name, is_personal FROM groups WHERE id = $1"#,
            id.get()
        )
        .fetch_optional(&*self.pool)
        .await?
        .ok_or(Error::NotFound {
            entity: "Group",
            id: id.to_string(),
        })?;

        Ok(row)
    }

    pub async fn get_all_groups(&self) -> Result<Vec<Group>> {
        let rows = sqlx::query_as!(
            Group,
            r#"
            SELECT id as "id: GroupId", name, is_personal
            FROM groups
            ORDER BY is_personal DESC, name
            "#
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn delete_group(&self, id: GroupId) -> Result<()> {
        // Transactional: remove all memberships first, then delete the group itself.
        let mut tx = self.pool.begin().await?;

        sqlx::query!(
            r#"
            DELETE FROM user_groups
               WHERE group_id = $1
           "#,
            id.get()
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            r#"
            DELETE FROM groups
            WHERE id = $1
            "#,
            id.get()
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }
}
