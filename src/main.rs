use actix_web::{middleware, web, App, HttpServer};
use golinks::{auth, db, handlers, middleware::IpAllowlistMiddleware, AppState};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // Configuration from environment variables
    let host = std::env::var("GOLINKS_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("GOLINKS_PORT").unwrap_or_else(|_| "8080".to_string());
    let bind_address = format!("{}:{}", host, port);
    
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:golinks.db".to_string());
    
    // Parse IP allowlist
    let ip_allowlist = auth::parse_ip_allowlist();
    if !ip_allowlist.is_empty() {
        log::info!("IP allowlist enabled with {} networks", ip_allowlist.len());
    }
    
    // Check if basic auth is configured
    let auth_user = std::env::var("GOLINKS_AUTH_USER").ok();
    let auth_pass = std::env::var("GOLINKS_AUTH_PASS").ok();
    if auth_user.is_some() && auth_pass.is_some() {
        log::info!("Basic authentication enabled for admin panel");
    }

    let pool = db::init_db(&database_url)
        .await
        .expect("Failed to initialize database");

    let app_state = web::Data::new(AppState::new(pool));

    log::info!("Starting GoLinks server on http://{}", bind_address);
    log::info!("Admin panel: http://{}/_/admin", bind_address);
    log::info!("Health check: http://{}/_/health", bind_address);
    log::info!("Database: {}", database_url);

    HttpServer::new(move || {
        let app = App::new()
            .app_data(app_state.clone())
            .wrap(middleware::Logger::default())
            .wrap(IpAllowlistMiddleware::new(ip_allowlist.clone()))
            .service(
                web::scope("/_")
                    .route("/health", web::get().to(handlers::health_check))
                    .route("/admin", web::get().to(handlers::admin_panel))
                    .route("/api/links", web::get().to(handlers::api_list_links))
                    .route("/api/links", web::post().to(handlers::api_create_link))
                    .route(
                        "/api/links/{short}",
                        web::put().to(handlers::api_update_link),
                    )
                    .route(
                        "/api/links/{short}",
                        web::delete().to(handlers::api_delete_link),
                    )
                    .route("/api/export", web::get().to(handlers::api_export))
                    .route("/api/import", web::post().to(handlers::api_import)),
            )
            .route("/{short:.*}", web::get().to(handlers::redirect));
            
        app
    })
    .bind(&bind_address)?
    .run()
    .await
}
