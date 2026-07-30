//! BrandZa Communications — landing site.
//! Axum HTTP server + embedded SurrealDB + Maud templates, in one binary.

mod content;
mod db;
mod views;

use axum::{
    extract::{Form, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use tower_http::{compression::CompressionLayer, services::ServeDir, trace::TraceLayer};

#[derive(Clone)]
struct AppState {
    db: db::Database,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,brandza=debug".into()),
        )
        .init();

    let data_dir = std::env::var("BRANDZA_DATA").unwrap_or_else(|_| "data/brandza.db".into());
    let db = db::init(&data_dir).await.expect("failed to open SurrealDB");
    let state = AppState { db };

    let app = Router::new()
        .route("/", get(landing))
        .route("/health", get(health))
        .route("/robots.txt", get(robots))
        .route("/sitemap.xml", get(sitemap))
        .route("/modal/{slug}", get(modal))
        .route("/api/contact", post(contact))
        .nest_service("/static", ServeDir::new("static"))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind");
    tracing::info!("BrandZa listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}

async fn landing() -> Html<String> {
    Html(views::landing().into_string())
}

/// Liveness probe for Coolify / container health checks.
async fn health() -> &'static str {
    "ok"
}

async fn robots() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "User-agent: *\nAllow: /\nSitemap: https://brandza.africa/sitemap.xml\n",
    )
}

async fn sitemap() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
            "  <url><loc>https://brandza.africa/</loc><changefreq>weekly</changefreq><priority>1.0</priority></url>\n",
            "</urlset>\n",
        ),
    )
}

async fn modal(Path(slug): Path<String>) -> impl IntoResponse {
    match views::modal_fragment(&slug) {
        Some(m) => (StatusCode::OK, Html(m.into_string())),
        None => (StatusCode::NOT_FOUND, Html(String::new())),
    }
}

#[derive(Debug, Deserialize)]
struct ContactForm {
    name: String,
    email: String,
    #[serde(default)]
    organization: String,
    message: String,
}

async fn contact(State(state): State<AppState>, Form(form): Form<ContactForm>) -> impl IntoResponse {
    let name = form.name.trim();
    let email = form.email.trim();
    let message = form.message.trim();

    if name.is_empty() || message.is_empty() {
        return Html(views::contact_error("Please share your name and a few details about your event.").into_string());
    }
    if !email.contains('@') || !email.contains('.') {
        return Html(views::contact_error("That email address doesn't look right — please check it.").into_string());
    }

    let record = db::NewContact {
        name: name.to_string(),
        email: email.to_string(),
        organization: form.organization.trim().to_string(),
        message: message.to_string(),
    };

    match db::save_contact(&state.db, &record).await {
        Ok(()) => Html(views::contact_success(name).into_string()),
        Err(e) => {
            tracing::error!("failed to save contact: {e}");
            Html(views::contact_error("Something went wrong on our end. Please try again shortly.").into_string())
        }
    }
}
