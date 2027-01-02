//! Optional Postgres parity checks; run with `REHEARSE_TEST_DATABASE_URL` set.

use micro_rehearse_backend::{PostgresStore, Store};

#[tokio::test]
async fn postgres_usage_roundtrip_and_quota_enforcement() {
    let Ok(database_url) = std::env::var("REHEARSE_TEST_DATABASE_URL") else {
        return;
    };
    let store = PostgresStore::connect(&database_url)
        .await
        .expect("connect postgres");
    let user_id = format!("test_usage_{}", uuid::Uuid::new_v4().simple());
    let day = chrono::NaiveDate::from_ymd_opt(2099, 1, 1).expect("date");

    assert_eq!(store.usage_get(&user_id, day).await.expect("get"), 0);
    assert_eq!(
        store
            .usage_try_consume(&user_id, day, 2)
            .await
            .expect("first consume"),
        (1, true)
    );
    assert_eq!(
        store
            .usage_try_consume(&user_id, day, 2)
            .await
            .expect("second consume"),
        (2, true)
    );
    assert_eq!(
        store
            .usage_try_consume(&user_id, day, 2)
            .await
            .expect("over limit"),
        (0, false)
    );
    assert_eq!(store.usage_get(&user_id, day).await.expect("get"), 2);
    assert_eq!(
        store
            .usage_increment(&user_id, day)
            .await
            .expect("unlimited increment"),
        3
    );
    assert_eq!(store.usage_get(&user_id, day).await.expect("get"), 3);
}
