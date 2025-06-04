use actix_web::{test, web, App};
use golinks::{handlers, AppState, GoLink, GoLinkRequest};
use tempfile::NamedTempFile;

#[actix_web::test]
async fn test_create_and_redirect() {
    let temp_file = NamedTempFile::new().unwrap();
    let app_state = web::Data::new(AppState::new(
        temp_file.path().to_string_lossy().to_string()
    ));

    let app = test::init_service(
        App::new()
            .app_data(app_state.clone())
            .route("/{short}", web::get().to(handlers::redirect))
            .route("/_/api/links", web::post().to(handlers::api_create_link))
    ).await;

    // Create a link
    let new_link = GoLinkRequest {
        short: "test".to_string(),
        url: "https://example.com".to_string(),
        is_dynamic: false,
    };

    let req = test::TestRequest::post()
        .uri("/_/api/links")
        .set_json(&new_link)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());

    // Test redirect
    let req = test::TestRequest::get()
        .uri("/test")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 302);
    assert_eq!(
        resp.headers().get("location").unwrap(),
        "https://example.com"
    );
}

#[actix_web::test]
async fn test_list_links() {
    let temp_file = NamedTempFile::new().unwrap();
    let app_state = web::Data::new(AppState::new(
        temp_file.path().to_string_lossy().to_string()
    ));

    let app = test::init_service(
        App::new()
            .app_data(app_state.clone())
            .route("/_/api/links", web::get().to(handlers::api_list_links))
            .route("/_/api/links", web::post().to(handlers::api_create_link))
    ).await;

    // Create some links
    for i in 1..=3 {
        let new_link = GoLinkRequest {
            short: format!("test{}", i),
            url: format!("https://example{}.com", i),
            is_dynamic: false,
        };

        let req = test::TestRequest::post()
            .uri("/_/api/links")
            .set_json(&new_link)
            .to_request();
        test::call_service(&app, req).await;
    }

    // List links
    let req = test::TestRequest::get()
        .uri("/_/api/links")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());

    let body: Vec<GoLink> = test::read_body_json(resp).await;
    assert_eq!(body.len(), 3);
}

#[actix_web::test]
async fn test_update_and_delete() {
    let temp_file = NamedTempFile::new().unwrap();
    let app_state = web::Data::new(AppState::new(
        temp_file.path().to_string_lossy().to_string()
    ));

    let app = test::init_service(
        App::new()
            .app_data(app_state.clone())
            .route("/_/api/links", web::post().to(handlers::api_create_link))
            .route("/_/api/links/{short}", web::put().to(handlers::api_update_link))
            .route("/_/api/links/{short}", web::delete().to(handlers::api_delete_link))
            .route("/{short}", web::get().to(handlers::redirect))
    ).await;

    // Create a link
    let new_link = GoLinkRequest {
        short: "test".to_string(),
        url: "https://example.com".to_string(),
        is_dynamic: false,
    };

    let req = test::TestRequest::post()
        .uri("/_/api/links")
        .set_json(&new_link)
        .to_request();
    test::call_service(&app, req).await;

    // Update it
    let update_link = GoLinkRequest {
        short: "test".to_string(),
        url: "https://updated.com".to_string(),
        is_dynamic: false,
    };

    let req = test::TestRequest::put()
        .uri("/_/api/links/test")
        .set_json(&update_link)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());

    // Verify update
    let req = test::TestRequest::get()
        .uri("/test")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.headers().get("location").unwrap(),
        "https://updated.com"
    );

    // Delete it
    let req = test::TestRequest::delete()
        .uri("/_/api/links/test")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());

    // Verify it's gone
    let req = test::TestRequest::get()
        .uri("/test")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 404);
}

#[actix_web::test]
async fn test_import_export() {
    let temp_file = NamedTempFile::new().unwrap();
    let app_state = web::Data::new(AppState::new(
        temp_file.path().to_string_lossy().to_string()
    ));

    // Create some test data
    app_state.create_link(GoLinkRequest {
        short: "docs".to_string(),
        url: "https://docs.rs".to_string(),
        is_dynamic: false,
    });
    app_state.create_link(GoLinkRequest {
        short: "crates".to_string(),
        url: "https://crates.io".to_string(),
        is_dynamic: false,
    });

    let app = test::init_service(
        App::new()
            .app_data(app_state.clone())
            .route("/_/api/export", web::get().to(handlers::api_export))
            .route("/_/api/import", web::post().to(handlers::api_import))
            .route("/_/api/links", web::get().to(handlers::api_list_links))
    ).await;

    // Export
    let req = test::TestRequest::get()
        .uri("/_/api/export")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    let exported: Vec<GoLink> = test::read_body_json(resp).await;
    assert_eq!(exported.len(), 2);

    // Create new instance and import
    let temp_file2 = NamedTempFile::new().unwrap();
    let app_state2 = web::Data::new(AppState::new(
        temp_file2.path().to_string_lossy().to_string()
    ));

    let app2 = test::init_service(
        App::new()
            .app_data(app_state2)
            .route("/_/api/import", web::post().to(handlers::api_import))
            .route("/_/api/links", web::get().to(handlers::api_list_links))
    ).await;

    // Import
    let req = test::TestRequest::post()
        .uri("/_/api/import")
        .set_json(&exported)
        .to_request();
    let resp = test::call_service(&app2, req).await;
    assert!(resp.status().is_success());

    // Verify
    let req = test::TestRequest::get()
        .uri("/_/api/links")
        .to_request();
    let resp = test::call_service(&app2, req).await;
    let imported: Vec<GoLink> = test::read_body_json(resp).await;
    assert_eq!(imported.len(), 2);
}

#[actix_web::test]
async fn test_dynamic_links() {
    let temp_file = NamedTempFile::new().unwrap();
    let app_state = AppState::new(temp_file.path().to_string_lossy().to_string());
    
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .route("/_/api/links", web::post().to(handlers::api_create_link))
            .route("/{short:.*}", web::get().to(handlers::redirect))
    ).await;
    
    // Create a dynamic link
    let new_link = GoLinkRequest {
        short: "gh".to_string(),
        url: "https://github.com/myorg".to_string(),
        is_dynamic: true,
    };
    
    let req = test::TestRequest::post()
        .uri("/_/api/links")
        .set_json(&new_link)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    // Test redirect with dynamic path (append-only for backward compatibility)
    let req = test::TestRequest::get()
        .uri("/gh/universe")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 302);
    
    let location = resp.headers().get("Location").unwrap();
    assert_eq!(location, "https://github.com/myorg/universe");
    
    // Test with multiple path segments
    let req = test::TestRequest::get()
        .uri("/gh/repo/subfolder")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 302);
    
    let location = resp.headers().get("Location").unwrap();
    assert_eq!(location, "https://github.com/myorg/repo/subfolder");
    
    // Create a pattern-based dynamic link with {*}
    let pattern_link = GoLinkRequest {
        short: "issue".to_string(),
        url: "https://github.com/myorg/{*}/issues".to_string(),
        is_dynamic: true,
    };
    
    let req = test::TestRequest::post()
        .uri("/_/api/links")
        .set_json(&pattern_link)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    // Test pattern-based redirect
    let req = test::TestRequest::get()
        .uri("/issue/universe")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 302);
    
    let location = resp.headers().get("Location").unwrap();
    assert_eq!(location, "https://github.com/myorg/universe/issues");
    
    // Create a non-dynamic link
    let static_link = GoLinkRequest {
        short: "static".to_string(),
        url: "https://static.com".to_string(),
        is_dynamic: false,
    };
    
    let req = test::TestRequest::post()
        .uri("/_/api/links")
        .set_json(&static_link)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    // Test that non-dynamic link returns 404 for paths
    let req = test::TestRequest::get()
        .uri("/static/path")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 404);
}