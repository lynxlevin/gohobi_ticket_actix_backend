use actix_web::{http, test, HttpMessage};
use entities::diaries_diary::{self, DiaryStatus};
use sea_orm::{ActiveModelTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::utils::{init_app, Connections};
use test_helpers::factory::{self, *};

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let [user_0, user_1] = factory::get_users(&db).await?;
    let user_relation = factory::user_relation(user_0.id, user_1.id).insert(&db.db).await?;
    let diary = factory::diary(user_relation.id)
        .user_1_status(DiaryStatus::Read)
        .insert(&db.db)
        .await?;

    let req = test::TestRequest::delete()
        .uri(&format!("/api/diaries/{}/", diary.id))
        .to_request();
    req.extensions_mut().insert(user_0.clone());
    let res = test::call_service(&app, req).await;

    assert_eq!(res.status(), http::StatusCode::NO_CONTENT);

    let diary_in_db = diaries_diary::Entity::find_by_id(diary.id).one(&db.db).await?;
    assert!(diary_in_db.is_none());

    Ok(())
}

#[actix_web::test]
async fn not_found_if_incorrect_id() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let [user_0, user_1, other_user, ..] = factory::get_users_four(&db).await?;
    let other_relation = factory::user_relation(user_1.id, other_user.id).insert(&db.db).await?;
    let other_relation_diary = factory::diary(other_relation.id).insert(&db.db).await?;

    for (diary_id, case) in vec![
        (other_relation_diary.id, "other_relation_diary.id"),
        (Uuid::now_v7(), "non-existent id"),
    ] {
        dbg!(case);
        let req = test::TestRequest::delete()
            .uri(&format!("/api/diaries/{}/", diary_id))
            .to_request();
        req.extensions_mut().insert(user_0.clone());
        let res = test::call_service(&app, req).await;

        assert_eq!(res.status(), http::StatusCode::NOT_FOUND);
    }

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, .. } = init_app().await?;

    let req = test::TestRequest::delete()
        .uri(&format!("/api/diaries/{}/", Uuid::now_v7()))
        .to_request();
    let res = test::call_service(&app, req).await;

    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}

mod first_diary_date {
    use chrono::{Days, Utc};
    use entities::user_relations_userrelation;

    use super::*;

    #[actix_web::test]
    async fn delete_oldest_diary_update_to_second_oldest() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let [user_0, user_1] = factory::get_users(&db).await?;
        let today = Utc::now().date_naive();
        let yesterday = today.checked_sub_days(Days::new(1)).unwrap();
        let user_relation = factory::user_relation(user_0.id, user_1.id)
            .first_diary_date(Some(yesterday))
            .insert(&db.db)
            .await?;
        let _second_oldest_diary = factory::diary(user_relation.id).date(today).insert(&db.db).await?;
        let oldest_diary = factory::diary(user_relation.id).date(yesterday).insert(&db.db).await?;

        let req = test::TestRequest::delete()
            .uri(&format!("/api/diaries/{}/", oldest_diary.id))
            .to_request();
        req.extensions_mut().insert(user_0.clone());
        let res = test::call_service(&app, req).await;

        assert_eq!(res.status(), http::StatusCode::NO_CONTENT);

        let user_relation_in_db = user_relations_userrelation::Entity::find_by_id(user_relation.id)
            .one(&db.db)
            .await?
            .unwrap();
        assert_eq!(user_relation_in_db.first_diary_date, Some(today));

        Ok(())
    }

    #[actix_web::test]
    async fn delete_oldest_diary_update_to_none() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let [user_0, user_1] = factory::get_users(&db).await?;
        let today = Utc::now().date_naive();
        let user_relation = factory::user_relation(user_0.id, user_1.id)
            .first_diary_date(Some(today))
            .insert(&db.db)
            .await?;
        let diary = factory::diary(user_relation.id).date(today).insert(&db.db).await?;

        let req = test::TestRequest::delete()
            .uri(&format!("/api/diaries/{}/", diary.id))
            .to_request();
        req.extensions_mut().insert(user_0.clone());
        let res = test::call_service(&app, req).await;

        assert_eq!(res.status(), http::StatusCode::NO_CONTENT);

        let user_relation_in_db = user_relations_userrelation::Entity::find_by_id(user_relation.id)
            .one(&db.db)
            .await?
            .unwrap();
        assert_eq!(user_relation_in_db.first_diary_date, None);

        Ok(())
    }
}
