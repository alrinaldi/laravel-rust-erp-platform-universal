use laravel::testing::prelude::*;

#[laravel::test]
async fn the_root_opens_the_landlord_login(app: Application) {
    app.get("/").await.assert_redirect_to("http://localhost/auth/login");
}
