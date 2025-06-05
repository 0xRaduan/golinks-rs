use crate::{auth::check_basic_auth, AppState, GoLink, GoLinkRequest};
use actix_web::{web, HttpResponse, Result};
use actix_web_httpauth::extractors::basic::BasicAuth;
use serde_json::json;

pub async fn redirect(path: web::Path<String>, data: web::Data<AppState>) -> Result<HttpResponse> {
    let full_path = path.into_inner();

    // Special case: redirect root to admin panel
    if full_path.is_empty() || full_path == "/" {
        return Ok(HttpResponse::Found()
            .append_header(("Location", "/_/admin"))
            .finish());
    }

    // First, try exact match
    if let Ok(Some(url)) = data.use_link(&full_path).await {
        Ok(HttpResponse::Found()
            .append_header(("Location", url))
            .finish())
    }
    // Then, try dynamic match
    else if let Ok(Some(url)) = data.use_dynamic_link(&full_path).await {
        Ok(HttpResponse::Found()
            .append_header(("Location", url))
            .finish())
    } else {
        // Extract just the short name (before any slash) for quick create
        let short_name = full_path.split('/').next().unwrap_or(&full_path);

        Ok(HttpResponse::NotFound()
            .content_type("text/html")
            .body(format!(
                r#"<!DOCTYPE html>
<html>
<head>
    <title>GoLink Not Found</title>
    <style>
        body {{ 
            font-family: system-ui, -apple-system, sans-serif; 
            max-width: 600px; 
            margin: 50px auto; 
            padding: 20px;
            background: #f5f5f5;
        }}
        .container {{
            background: white;
            border-radius: 8px;
            padding: 30px;
            box-shadow: 0 2px 4px rgba(0,0,0,0.1);
        }}
        h1 {{ 
            color: #d32f2f; 
            margin-top: 0;
        }}
        .not-found-link {{
            background: #ffebee;
            padding: 8px 12px;
            border-radius: 4px;
            display: inline-block;
            font-family: monospace;
            color: #c62828;
            margin: 10px 0;
        }}
        .quick-create {{
            background: #f5f5f5;
            border-radius: 8px;
            padding: 20px;
            margin: 20px 0;
        }}
        .quick-create h3 {{
            margin-top: 0;
            color: #333;
        }}
        .form-group {{
            margin-bottom: 15px;
        }}
        label {{
            display: block;
            margin-bottom: 5px;
            font-weight: 500;
            color: #555;
        }}
        input[type="url"] {{
            width: 100%;
            padding: 10px 12px;
            border: 1px solid #ddd;
            border-radius: 4px;
            font-size: 14px;
            box-sizing: border-box;
        }}
        input[type="url"]:focus {{
            outline: none;
            border-color: #1976d2;
        }}
        .button-group {{
            display: flex;
            gap: 10px;
            margin-top: 15px;
        }}
        button {{
            background: #1976d2;
            color: white;
            border: none;
            padding: 10px 20px;
            border-radius: 4px;
            cursor: pointer;
            font-size: 14px;
            font-weight: 500;
        }}
        button:hover {{ 
            background: #1565c0; 
        }}
        button:disabled {{
            background: #ccc;
            cursor: not-allowed;
        }}
        .secondary-button {{
            background: #757575;
        }}
        .secondary-button:hover {{
            background: #616161;
        }}
        a {{ 
            color: #1976d2; 
            text-decoration: none; 
        }}
        a:hover {{ 
            text-decoration: underline; 
        }}
        .success {{
            color: #2e7d32;
            margin-top: 10px;
            display: none;
        }}
        .error {{
            color: #d32f2f;
            margin-top: 10px;
            display: none;
        }}
        .checkbox-label {{
            display: flex;
            align-items: center;
            cursor: pointer;
            font-weight: normal;
        }}
        .checkbox-label input {{
            margin-right: 8px;
        }}
        .dynamic-help {{
            font-size: 12px;
            color: #666;
            margin-top: 5px;
            margin-left: 24px;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>GoLink Not Found</h1>
        <p>The link <span class="not-found-link">{}</span> does not exist.</p>
        
        <div class="quick-create">
            <h3>Quick Create This Link</h3>
            <form id="quickCreateForm" onsubmit="createLink(event)">
                <div class="form-group">
                    <label for="url">Destination URL</label>
                    <input type="url" id="url" required placeholder="https://example.com" autofocus>
                </div>
                <div class="form-group">
                    <label class="checkbox-label">
                        <input type="checkbox" id="is_dynamic">
                        <span>Dynamic Link</span>
                    </label>
                    <div class="dynamic-help">Use {{*}} in URL to capture path segments</div>
                </div>
                <div class="button-group">
                    <button type="submit" id="createButton">Create Link</button>
                    <button type="button" class="secondary-button" onclick="window.location.href='/_/admin'">Go to Admin Panel</button>
                </div>
                <div class="success" id="successMessage">Link created! Redirecting...</div>
                <div class="error" id="errorMessage"></div>
            </form>
        </div>
    </div>
    
    <script>
        async function createLink(event) {{
            event.preventDefault();
            
            const button = document.getElementById('createButton');
            const successMsg = document.getElementById('successMessage');
            const errorMsg = document.getElementById('errorMessage');
            
            button.disabled = true;
            button.textContent = 'Creating...';
            successMsg.style.display = 'none';
            errorMsg.style.display = 'none';
            
            const data = {{
                short: '{}',
                url: document.getElementById('url').value,
                is_dynamic: document.getElementById('is_dynamic').checked
            }};
            
            try {{
                const response = await fetch('/_/api/links', {{
                    method: 'POST',
                    headers: {{ 'Content-Type': 'application/json' }},
                    body: JSON.stringify(data)
                }});
                
                if (response.ok) {{
                    successMsg.style.display = 'block';
                    setTimeout(() => {{
                        window.location.href = '/_/admin';
                    }}, 1000);
                }} else {{
                    const error = await response.text();
                    errorMsg.textContent = 'Failed to create link: ' + error;
                    errorMsg.style.display = 'block';
                    button.disabled = false;
                    button.textContent = 'Create Link';
                }}
            }} catch (error) {{
                errorMsg.textContent = 'Network error: ' + error.message;
                errorMsg.style.display = 'block';
                button.disabled = false;
                button.textContent = 'Create Link';
            }}
        }}
    </script>
</body>
</html>"#,
                full_path, short_name
            )))
    }
}

pub async fn api_list_links(data: web::Data<AppState>) -> Result<HttpResponse> {
    match data.list_links().await {
        Ok(links) => Ok(HttpResponse::Ok().json(links)),
        Err(_) => Ok(HttpResponse::InternalServerError().body("Database error")),
    }
}

pub async fn api_create_link(
    link: web::Json<GoLinkRequest>,
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    match data.create_link(link.into_inner()).await {
        Ok(golink) => Ok(HttpResponse::Ok().json(golink)),
        Err(_) => Ok(HttpResponse::InternalServerError().body("Failed to create link")),
    }
}

pub async fn api_update_link(
    path: web::Path<String>,
    link: web::Json<GoLinkRequest>,
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    let short = path.into_inner();

    match data.update_link(&short, link.into_inner()).await {
        Ok(Some(updated)) => Ok(HttpResponse::Ok().json(updated)),
        Ok(None) => Ok(HttpResponse::NotFound().body("Link not found")),
        Err(_) => Ok(HttpResponse::InternalServerError().body("Database error")),
    }
}

pub async fn api_delete_link(
    path: web::Path<String>,
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    let short = path.into_inner();

    match data.delete_link(&short).await {
        Ok(true) => Ok(HttpResponse::Ok().body("Link deleted")),
        Ok(false) => Ok(HttpResponse::NotFound().body("Link not found")),
        Err(_) => Ok(HttpResponse::InternalServerError().body("Database error")),
    }
}

pub async fn api_export(data: web::Data<AppState>) -> Result<HttpResponse> {
    match data.list_links().await {
        Ok(links) => Ok(HttpResponse::Ok()
            .content_type("application/json")
            .append_header((
                "Content-Disposition",
                "attachment; filename=\"golinks-export.json\"",
            ))
            .json(links)),
        Err(_) => Ok(HttpResponse::InternalServerError().body("Database error")),
    }
}

pub async fn api_import(
    links: web::Json<Vec<GoLink>>,
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    let mut imported = 0;
    let mut errors = 0;

    for link in links.iter() {
        let request = GoLinkRequest {
            short: link.short.clone(),
            url: link.url.clone(),
            is_dynamic: link.is_dynamic,
        };

        match data.create_link(request).await {
            Ok(_) => imported += 1,
            Err(_) => errors += 1,
        }
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "imported": imported,
        "errors": errors,
        "total": imported + errors
    })))
}

pub async fn admin_panel(auth: Option<BasicAuth>) -> Result<HttpResponse> {
    // Check basic auth if configured
    check_basic_auth(auth).await?;
    
    Ok(HttpResponse::Ok()
        .content_type("text/html")
        .body(include_str!("admin.html")))
}

pub async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "status": "healthy",
        "service": "golinks",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}
