use actix_web::{dev::ServiceRequest, error, Error, HttpResponse};
use actix_web_httpauth::extractors::basic::BasicAuth;
use ipnetwork::IpNetwork;
use std::net::IpAddr;
use std::str::FromStr;

/// Check if the client IP is in the allowlist
pub fn check_ip_allowlist(req: &ServiceRequest, allowlist: &[IpNetwork]) -> bool {
    // If no allowlist is configured, allow all
    if allowlist.is_empty() {
        return true;
    }

    // Get client IP, considering reverse proxy headers if configured
    let client_ip = if std::env::var("GOLINKS_TRUST_PROXY").unwrap_or_default() == "true" {
        // Check X-Forwarded-For first, then X-Real-IP
        req.headers()
            .get("x-forwarded-for")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.split(',').next()) // Take first IP in chain
            .and_then(|s| IpAddr::from_str(s.trim()).ok())
            .or_else(|| {
                req.headers()
                    .get("x-real-ip")
                    .and_then(|h| h.to_str().ok())
                    .and_then(|s| IpAddr::from_str(s).ok())
            })
            .or_else(|| req.peer_addr().map(|addr| addr.ip()))
    } else {
        req.peer_addr().map(|addr| addr.ip())
    };

    if let Some(ip) = client_ip {
        // Check if IP is in any of the allowed networks
        allowlist.iter().any(|network| network.contains(ip))
    } else {
        // If we can't determine the IP, deny access
        false
    }
}

/// Parse IP allowlist from environment variable
pub fn parse_ip_allowlist() -> Vec<IpNetwork> {
    std::env::var("GOLINKS_IP_ALLOWLIST")
        .ok()
        .and_then(|s| {
            if s.trim().is_empty() {
                None
            } else {
                Some(s)
            }
        })
        .map(|s| {
            s.split(',')
                .filter_map(|network| {
                    let trimmed = network.trim();
                    // Handle single IPs by adding /32 or /128
                    let network_str = if trimmed.contains('/') {
                        trimmed.to_string()
                    } else if trimmed.contains(':') {
                        format!("{}/128", trimmed) // IPv6
                    } else {
                        format!("{}/32", trimmed) // IPv4
                    };
                    
                    match IpNetwork::from_str(&network_str) {
                        Ok(n) => {
                            log::info!("Added IP network to allowlist: {}", n);
                            Some(n)
                        }
                        Err(e) => {
                            log::warn!("Invalid IP network '{}': {}", trimmed, e);
                            None
                        }
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Check HTTP Basic Auth for admin panel
pub async fn check_basic_auth(
    auth: Option<BasicAuth>,
) -> Result<(), Error> {
    let username = std::env::var("GOLINKS_AUTH_USER").ok();
    let password = std::env::var("GOLINKS_AUTH_PASS").ok();

    // If no auth is configured, allow access
    if username.is_none() || password.is_none() {
        return Ok(());
    }

    let username = username.unwrap();
    let password = password.unwrap();

    match auth {
        Some(auth) => {
            if auth.user_id() == username && auth.password().map(|p| p == &password).unwrap_or(false) {
                Ok(())
            } else {
                Err(error::ErrorUnauthorized("Invalid credentials"))
            }
        }
        None => Err(error::ErrorUnauthorized("Authentication required")),
    }
}

/// Create 403 Forbidden response
pub fn forbidden_response() -> HttpResponse {
    HttpResponse::Forbidden()
        .content_type("text/html")
        .body(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>403 Forbidden</title>
    <style>
        body { 
            font-family: system-ui, -apple-system, sans-serif; 
            display: flex;
            align-items: center;
            justify-content: center;
            height: 100vh;
            margin: 0;
            background: #f5f5f5;
        }
        .container {
            text-align: center;
            background: white;
            padding: 40px;
            border-radius: 8px;
            box-shadow: 0 2px 8px rgba(0,0,0,0.1);
        }
        h1 { 
            color: #d32f2f; 
            margin-top: 0;
        }
        p {
            color: #666;
            margin-bottom: 0;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>403 Forbidden</h1>
        <p>Access denied. Your IP address is not allowed.</p>
    </div>
</body>
</html>"#,
        )
}