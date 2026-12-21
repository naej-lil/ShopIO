//! Spec plataforma/despliegue — CA1, CA2.

use api::{app, state::AppState};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn get(state: AppState, uri: &str) -> (StatusCode, String) {
    let response = app(state)
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

fn site() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<h1>inicio</h1>").unwrap();
    std::fs::create_dir(dir.path().join("comparar")).unwrap();
    std::fs::write(dir.path().join("comparar/index.html"), "<h1>comparar</h1>").unwrap();
    std::fs::write(dir.path().join("404.html"), "<h1>no existe</h1>").unwrap();
    dir
}

#[tokio::test]
async fn serves_web_pages_when_static_dir_is_set() {
    let dir = site();
    let state = AppState::for_tests().with_static_dir(dir.path());

    assert_eq!(
        get(state.clone(), "/").await,
        (StatusCode::OK, "<h1>inicio</h1>".into())
    );
    assert_eq!(
        get(state, "/comparar/").await,
        (StatusCode::OK, "<h1>comparar</h1>".into())
    );
}

#[tokio::test]
async fn unknown_page_returns_web_404_and_api_keeps_working() {
    let dir = site();
    let state = AppState::for_tests().with_static_dir(dir.path());

    assert_eq!(
        get(state.clone(), "/no-existe").await,
        (StatusCode::NOT_FOUND, "<h1>no existe</h1>".into())
    );
    let (status, body) = get(state, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("\"status\":\"ok\""));
}
