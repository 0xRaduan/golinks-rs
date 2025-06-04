use actix_web::{middleware, web, App, HttpServer};
use golinks::{handlers, AppState};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    
    let data_file = "golinks.json".to_string();
    let app_state = web::Data::new(AppState::new(data_file));
    
    log::info!("Starting GoLinks server on http://localhost:8080");
    log::info!("Admin panel: http://localhost:8080/_/admin");
    
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .wrap(middleware::Logger::default())
            .service(
                web::scope("/_")
                    .route("/admin", web::get().to(handlers::admin_panel))
                    .route("/api/links", web::get().to(handlers::api_list_links))
                    .route("/api/links", web::post().to(handlers::api_create_link))
                    .route("/api/links/{short}", web::put().to(handlers::api_update_link))
                    .route("/api/links/{short}", web::delete().to(handlers::api_delete_link))
                    .route("/api/export", web::get().to(handlers::api_export))
                    .route("/api/import", web::post().to(handlers::api_import))
            )
            .route("/{short:.*}", web::get().to(handlers::redirect))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}