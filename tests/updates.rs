use app::models::{Update, User};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_published_updates_are_visible(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let now = laravel::now().timestamp();

    for (slug, published_at) in [
        ("published", Some(now)),
        ("draft", None),
        (
            "scheduled",
            Some(now.checked_add(std::time::Duration::from_secs(3600))?),
        ),
    ] {
        create!(Update {
            user_id: author.id,
            slug: slug.to_owned(),
            title: "Studio update".to_owned(),
            description: "A short summary".to_owned(),
            category: "studio-note".to_owned(),
            body: db::Json(vec!["First paragraph".to_owned(), "Second paragraph".to_owned()]),
            published_at: published_at,
        })
        .await?;
    }

    app.get("/updates/published")
        .await
        .assert_inertia()
        .component("updates/show")
        .equals("article.title", "Studio update")
        .equals("article.type", "Studio note")
        .equals("article.paragraphs.1", "Second paragraph");

    for slug in ["draft", "scheduled", "missing"] {
        app.get(format!("/updates/{slug}")).await.assert_not_found();
    }

    Ok(())
}
