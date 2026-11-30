// Integration test cho HTTP (≈ supertest). Gọi router trực tiếp, không mở cổng mạng.
use api::{routes, state};
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use tower::ServiceExt; // .oneshot(): gửi 1 request vào router

// Trả (status, body dạng String) để kiểm cả error JSON.
async fn call(app: &axum::Router, method: Method, uri: &str) -> (StatusCode, String) {
    let req = Request::builder().method(method).uri(uri).body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn book_then_cancel() {
    let app = routes::router(state::new_state());
    assert_eq!(call(&app, Method::POST, "/api/seats/A1/book").await.0, StatusCode::OK);

    let (status, body) = call(&app, Method::POST, "/api/seats/A1/book").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.contains(r#""code":"seat_booked""#), "{body}");

    assert_eq!(call(&app, Method::DELETE, "/api/seats/A1/book").await.0, StatusCode::OK);

    let (status, body) = call(&app, Method::DELETE, "/api/seats/A1/book").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.contains(r#""code":"seat_free""#), "{body}");
}

#[tokio::test]
async fn unknown_seat_is_404() {
    let app = routes::router(state::new_state());
    let (status, body) = call(&app, Method::POST, "/api/seats/Z9/book").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains(r#""code":"seat_not_found""#), "{body}");
}

#[tokio::test]
async fn held_seat_is_409_with_code() {
    let app = routes::router(state::new_state());
    let (status, body) = call(&app, Method::POST, "/api/seats/C5/book").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.contains(r#""code":"seat_held""#), "{body}");
}
