use actix_web::{get, App, HttpResponse, HttpServer, Result};
use actix_files::Files;
use std::env;

#[get("/")]
async fn index() -> Result<HttpResponse> {
    let html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Rust Web Server Example</title>
    <style>
        body {
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            margin: 0;
            padding: 0;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
        }
        .container {
            background: white;
            padding: 2rem;
            border-radius: 10px;
            box-shadow: 0 10px 30px rgba(0,0,0,0.2);
            text-align: center;
            max-width: 600px;
            margin: 1rem;
        }
        h1 {
            color: #333;
            margin-bottom: 1rem;
        }
        p {
            color: #666;
            line-height: 1.6;
            margin-bottom: 1rem;
        }
        .feature {
            background: #f8f9fa;
            padding: 1rem;
            border-radius: 5px;
            margin: 1rem 0;
            border-left: 4px solid #667eea;
        }
        .status {
            background: #d4edda;
            color: #155724;
            padding: 0.5rem;
            border-radius: 5px;
            margin: 1rem 0;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>🚀 Rust Web Server</h1>
        <p>Welcome to your Rust web application! This server is built with Actix-web and runs on localhost.</p>
        
        <div class="feature">
            <h3>✨ Features</h3>
            <ul style="text-align: left;">
                <li>Built with Rust and Actix-web</li>
                <li>Configurable port via environment variable</li>
                <li>Standard Rust build process</li>
                <li>Responsive HTML page</li>
            </ul>
        </div>
        
        <div class="status">
            ✅ Server is running successfully!
        </div>
        
        <p><strong>Port:</strong> <span id="port"></span></p>
        <p><strong>Environment:</strong> <span id="env"></span></p>
    </div>
    
    <script>
        // Display current port and environment info
        document.getElementById('port').textContent = window.location.port || '80';
        document.getElementById('env').textContent = window.location.hostname === 'localhost' ? 'Development' : 'Production';
    </script>
</body>
</html>
    "#;
    
    Ok(HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html))
}

#[get("/api/status")]
async fn status() -> Result<HttpResponse> {
    let status = serde_json::json!({
        "status": "running",
        "framework": "actix-web",
        "language": "rust",
        "timestamp": chrono::Utc::now().to_rfc3339()
    });
    
    Ok(HttpResponse::Ok()
        .content_type("application/json")
        .json(status))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    
    // Get port from environment variable, default to 8080
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let port: u16 = port.parse().expect("PORT must be a valid number");
    
    let bind_address = format!("127.0.0.1:{}", port);
    
    println!("🚀 Starting Rust web server on http://{}", bind_address);
    println!("📝 Environment: PORT={}", port);
    println!("🔗 Visit http://localhost:{} to see the application", port);
    
    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(status)
            .service(Files::new("/static", "./static").show_files_listing())
    })
    .bind(bind_address)?
    .run()
    .await
} 