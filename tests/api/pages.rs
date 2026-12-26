use crate::helpers::spawn_app;

#[tokio::test]
async fn home_page_serves_unified_portfolio_sections() {
    let app = spawn_app().await;

    let response = app
        .api_client
        .get(&format!("{}/", &app.address))
        .send()
        .await
        .expect("Failed to execute request.");

    assert_eq!(response.status().as_u16(), 200);
    let body = response.text().await.unwrap();

    assert!(body.contains(r#"id="projects""#));
    assert!(body.contains(r#"id="experience""#));
    assert!(body.contains(r#"id="writing""#));
    assert!(body.contains(r#"id="newsletter""#));
    assert!(body.contains("/blog/surrealdb-xor-check/"));
    assert!(body.contains("/blog/astro-rust/"));
    assert!(body.contains("/blog/linkedin-queens-game/"));
    assert!(body.contains("/projects/exec-hub/"));
    assert!(body.contains(r#"href="/login""#));

    app.cleanup_test_db().await.unwrap();
}

#[tokio::test]
async fn legacy_about_and_blog_routes_redirect_to_home_sections() {
    let app = spawn_app().await;

    let cases = [
        ("/about", "/#experience"),
        ("/about/", "/#experience"),
        ("/blog", "/#writing"),
        ("/blog/", "/#writing"),
    ];

    for (path, expected_location) in cases {
        let response = app
            .api_client
            .get(&format!("{}{}", &app.address, path))
            .send()
            .await
            .expect("Failed to execute request.");

        assert_eq!(
            response.status().as_u16(),
            307,
            "expected 307 redirect for {path}"
        );
        assert_eq!(
            response.headers().get("Location").unwrap(),
            expected_location,
            "unexpected redirect target for {path}"
        );
    }

    app.cleanup_test_db().await.unwrap();
}

#[tokio::test]
async fn individual_blog_posts_and_project_pages_remain_accessible() {
    let app = spawn_app().await;

    for path in [
        "/blog/surrealdb-xor-check",
        "/blog/linkedin-queens-game",
        "/projects/exec-hub/",
    ] {
        let response = app
            .api_client
            .get(&format!("{}{}", &app.address, path))
            .send()
            .await
            .expect("Failed to execute request.");

        assert_eq!(
            response.status().as_u16(),
            200,
            "expected 200 OK for {path}"
        );
    }

    app.cleanup_test_db().await.unwrap();
}
