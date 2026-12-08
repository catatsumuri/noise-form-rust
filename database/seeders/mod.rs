use laravel::db::{self, seeder};
use laravel::model::create;
use laravel::time::{Timestamp, civil, tz::TimeZone};
use serde_json::{Map, Value};

use crate::models::{Update, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let author = match User::query()
        .filter(User::email.eq("studio@example.com"))
        .first()
        .await?
    {
        Some(author) => author,
        None => {
            create!(User::factory() {
                name: "NOISE / FORM",
                email: "studio@example.com",
            })
            .await?
        }
    };

    let articles: Map<String, Value> = serde_json::from_str(include_str!("data/updates.json"))?;

    for (slug, article) in &articles {
        // Re-running the seeder keeps existing rows, as in the PHP seeder.
        if Update::query()
            .filter(Update::slug.eq(slug.as_str()))
            .exists()
            .await?
        {
            continue;
        }

        let text = |key: &str| article[key].as_str().unwrap_or_default().to_owned();
        let paragraphs: Vec<String> = serde_json::from_value(article["paragraphs"].clone())?;

        create!(Update {
            user_id: author.id,
            slug: slug.clone(),
            title: text("title"),
            description: text("description"),
            category: text("type").to_lowercase().replace(' ', "-"),
            body: db::Json(paragraphs),
            image_path: Some(text("image").trim_start_matches('/').to_owned()),
            image_alt: Some(text("imageAlt")),
            published_at: Some(month_start(&text("date"))?),
        })
        .await?;
    }

    Ok(())
}

/// "05.2026" is the first day of that month at midnight UTC.
fn month_start(value: &str) -> laravel::Result<Timestamp> {
    let (month, year) = value.split_once('.').unwrap_or_default();
    let date: civil::Date = format!("{year}-{month}-01").parse()?;

    Ok(date.to_zoned_datetime(TimeZone::UTC)?.timestamp())
}
