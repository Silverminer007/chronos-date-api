use sqlx::PgPool;

use super::model::PushSubscription;

pub async fn upsert(
    db: &PgPool,
    user_id: i64,
    endpoint: &str,
    p256dh: &str,
    auth: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO pushsubscription (user_id, endpoint, p256dh, auth)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (endpoint)
         DO UPDATE SET p256dh = EXCLUDED.p256dh, auth = EXCLUDED.auth, user_id = EXCLUDED.user_id",
    )
    .bind(user_id)
    .bind(endpoint)
    .bind(p256dh)
    .bind(auth)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_by_endpoint(
    db: &PgPool,
    endpoint: &str,
) -> Result<Option<PushSubscription>, sqlx::Error> {
    sqlx::query_as::<_, PushSubscription>(
        "SELECT id, user_id, endpoint, p256dh, auth FROM pushsubscription WHERE endpoint = $1",
    )
    .bind(endpoint)
    .fetch_optional(db)
    .await
}

pub async fn find_by_user_id(
    db: &PgPool,
    user_id: i64,
) -> Result<Vec<PushSubscription>, sqlx::Error> {
    sqlx::query_as::<_, PushSubscription>(
        "SELECT id, user_id, endpoint, p256dh, auth FROM pushsubscription WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(db)
    .await
}

pub async fn delete_by_endpoint(db: &PgPool, endpoint: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM pushsubscription WHERE endpoint = $1")
        .bind(endpoint)
        .execute(db)
        .await?;
    Ok(())
}

// ── Tests ──────────────────────────────────────────────────────────────────────
//
// These correspond to the deleted PushSubscriptionServiceTest:
//   upsert_*        → saveSubscription (B1: existing vs. new endpoint)
//   delete_*        → deleteByEndpoint  (B1: found vs. not-found)
//   find_by_endpoint_* → isSubscriptionKnown (B1: found vs. not-found)
//   find_by_user_id_* → getAllForUser
//
// Run with DATABASE_URL pointing at a local PostgreSQL instance.
//
#[cfg(test)]
mod tests {
    use super::*;

    const EP1: &str = "https://push.example.com/sub/1";
    const EP2: &str = "https://push.example.com/sub/2";
    const EP3: &str = "https://push.example.com/sub/3";

    // saveSubscription (B1=false): new endpoint → insert
    #[sqlx::test(migrations = "./migrations")]
    async fn upsert_inserts_new_subscription(pool: PgPool) {
        upsert(&pool, 1, EP1, "p256dh_val", "auth_val").await.unwrap();

        let sub = find_by_endpoint(&pool, EP1).await.unwrap().unwrap();
        assert_eq!(sub.user_id, 1);
        assert_eq!(sub.p256dh, "p256dh_val");
        assert_eq!(sub.auth, "auth_val");
        assert_eq!(sub.endpoint, EP1);
    }

    // saveSubscription (B1=true): existing endpoint → replace (upsert overwrites)
    #[sqlx::test(migrations = "./migrations")]
    async fn upsert_replaces_existing_subscription_for_same_endpoint(pool: PgPool) {
        upsert(&pool, 1, EP1, "p256dh_old", "auth_old").await.unwrap();
        upsert(&pool, 2, EP1, "p256dh_new", "auth_new").await.unwrap();

        let sub = find_by_endpoint(&pool, EP1).await.unwrap().unwrap();
        assert_eq!(sub.user_id, 2, "user_id should be updated");
        assert_eq!(sub.p256dh, "p256dh_new");
        assert_eq!(sub.auth, "auth_new");

        // Exactly one row survives — no duplicate
        let subs = find_by_user_id(&pool, 2).await.unwrap();
        assert_eq!(subs.len(), 1);
    }

    // deleteByEndpoint (B1=true): found → deleted
    #[sqlx::test(migrations = "./migrations")]
    async fn delete_by_endpoint_removes_existing_subscription(pool: PgPool) {
        upsert(&pool, 1, EP1, "p", "a").await.unwrap();
        assert!(find_by_endpoint(&pool, EP1).await.unwrap().is_some());

        delete_by_endpoint(&pool, EP1).await.unwrap();

        assert!(find_by_endpoint(&pool, EP1).await.unwrap().is_none());
    }

    // deleteByEndpoint (B1=false): not found → no-op, no error
    #[sqlx::test(migrations = "./migrations")]
    async fn delete_by_endpoint_is_noop_when_not_found(pool: PgPool) {
        delete_by_endpoint(&pool, "https://push.example.com/nonexistent")
            .await
            .unwrap();
    }

    // isSubscriptionKnown (B1=true): found → Some
    #[sqlx::test(migrations = "./migrations")]
    async fn find_by_endpoint_returns_some_when_subscription_exists(pool: PgPool) {
        upsert(&pool, 5, EP1, "p", "a").await.unwrap();
        assert!(find_by_endpoint(&pool, EP1).await.unwrap().is_some());
    }

    // isSubscriptionKnown (B1=false): not found → None
    #[sqlx::test(migrations = "./migrations")]
    async fn find_by_endpoint_returns_none_when_subscription_missing(pool: PgPool) {
        assert!(find_by_endpoint(&pool, "https://push.example.com/missing")
            .await
            .unwrap()
            .is_none());
    }

    // getAllForUser: returns all subscriptions for the given user, not others
    #[sqlx::test(migrations = "./migrations")]
    async fn find_by_user_id_returns_only_that_users_subscriptions(pool: PgPool) {
        upsert(&pool, 42, EP1, "p1", "a1").await.unwrap();
        upsert(&pool, 42, EP2, "p2", "a2").await.unwrap();
        upsert(&pool, 99, EP3, "p3", "a3").await.unwrap();

        let subs = find_by_user_id(&pool, 42).await.unwrap();
        assert_eq!(subs.len(), 2);
        assert!(subs.iter().all(|s| s.user_id == 42));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn find_by_user_id_returns_empty_when_user_has_no_subscriptions(pool: PgPool) {
        let subs = find_by_user_id(&pool, 999).await.unwrap();
        assert!(subs.is_empty());
    }
}
