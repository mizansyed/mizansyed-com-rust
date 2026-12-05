use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_view_is("home")
        .assert_see("my name is")
        .assert_see("https://github.com/mizansyed")
        .assert_see("https://www.linkedin.com/in/mizansyed")
        .assert_see("https://twitter.com/mizansyed")
        .assert_see("https://bsky.app/profile/mizansyed.bsky.social")
        .assert_see("https://dev-null.sh/@mizansyed")
        .assert_see("application/ld+json")
        .assert_see("https://www.mizansyed.com/og.png");
}
