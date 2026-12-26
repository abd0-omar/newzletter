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
    assert!(body
        .contains("How to use Askama and Axum with Astro for server-side dynamic data injection"));
    assert!(!body.to_ascii_lowercase().contains("rinja"));
    assert!(body.contains("/blog/linkedin-queens-game/"));
    assert!(body.contains("/projects/exec-hub/"));
    assert!(body.contains(r#"href="/login""#));
    assert!(body.contains(
        r#"href="https://drive.google.com/file/d/1_-vuaTUpLmBy8EY4ivTjZRMsQOx65ogk/view?usp=drive_link""#
    ));
    assert!(!body.contains("/Abdelrahman-Omar-Software-Engineer-Resume.pdf"));
    assert!(body.contains(r#"<link rel="canonical" href="https://talga.dev/">"#));
    assert!(body.contains(r#"<meta property="og:url" content="https://talga.dev/">"#));
    assert!(body.contains(r#"href="https://talga.dev/rss.xml""#));
    assert!(!body.contains("https://example.com"));
    assert!(!body.contains("blog-placeholder-1"));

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
        "/blog/astro-rust",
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

        if path == "/blog/astro-rust" {
            let body = response.text().await.unwrap();
            assert!(body.contains("Integrating Rust with Astro Using Askama"));
            assert!(body.contains("#customizing-askama-syntax"));
            assert!(body.contains("<code>askama.toml</code>"));
            assert!(body.contains("https://askama.rs/"));
            assert!(body.contains("Last updated:"));
            assert!(!body.contains("rinja.toml"));
            assert!(!body.contains("Rinja-Axum"));
        }
    }

    app.cleanup_test_db().await.unwrap();
}

#[tokio::test]
async fn seo_metadata_rss_and_sitemap_use_production_origin() {
    let app = spawn_app().await;

    for path in [
        "/",
        "/projects/exec-hub/",
        "/blog/surrealdb-xor-check",
        "/rss.xml",
        "/sitemap-index.xml",
        "/sitemap-0.xml",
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
        let body = response.text().await.unwrap();
        assert!(
            body.contains("https://talga.dev/"),
            "expected https://talga.dev/ in {path}"
        );
        assert!(
            !body.contains("https://example.com"),
            "unexpected starter URL https://example.com in {path}"
        );
    }

    let home_body = app
        .api_client
        .get(&format!("{}/", &app.address))
        .send()
        .await
        .expect("Failed to fetch home page.")
        .text()
        .await
        .unwrap();

    let og_image_prefix = r#"<meta property="og:image" content="https://talga.dev"#;
    let start = home_body
        .find(og_image_prefix)
        .expect("home page missing talga.dev og:image meta tag")
        + og_image_prefix.len();
    let end = home_body[start..]
        .find('"')
        .expect("unterminated og:image content attribute");
    let og_image_path = &home_body[start..start + end];
    assert!(
        !og_image_path.is_empty(),
        "expected non-empty og:image asset path"
    );

    let og_image_response = app
        .api_client
        .get(&format!("{}{}", &app.address, og_image_path))
        .send()
        .await
        .expect("Failed to fetch home og:image asset.");
    assert_eq!(
        og_image_response.status().as_u16(),
        200,
        "expected 200 OK for home og:image asset {og_image_path}"
    );

    let exec_hub_body = app
        .api_client
        .get(&format!("{}/projects/exec-hub/", &app.address))
        .send()
        .await
        .expect("Failed to fetch Exec Hub page.")
        .text()
        .await
        .unwrap();
    assert!(exec_hub_body.contains(
        r#"<meta property="og:image" content="https://talga.dev/videos/exec-hub-poster.jpg">"#
    ));

    let exec_hub_poster = app
        .api_client
        .get(&format!("{}/videos/exec-hub-poster.jpg", &app.address))
        .send()
        .await
        .expect("Failed to fetch Exec Hub poster.")
        .status()
        .as_u16();
    assert_eq!(exec_hub_poster, 200);

    let rss_body = app
        .api_client
        .get(&format!("{}/rss.xml", &app.address))
        .send()
        .await
        .expect("Failed to fetch rss.xml.")
        .text()
        .await
        .unwrap();
    assert!(!rss_body.contains("Welcome to my website!"));
    assert!(rss_body
        .contains("How to use Askama and Axum with Astro for server-side dynamic data injection"));
    assert!(!rss_body.to_ascii_lowercase().contains("rinja"));

    app.cleanup_test_db().await.unwrap();
}
