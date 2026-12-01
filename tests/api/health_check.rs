use crate::helpers::spawn_app;

#[tokio::test]
async fn health_check() {

    let app = spawn_app().await;

    let route = app.route("/health_check");
}