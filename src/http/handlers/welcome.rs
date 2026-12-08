use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, tz::TimeZone};
use serde::Serialize;

#[derive(db::FromRow)]
struct UpdateRow {
    slug: String,
    title: String,
    description: String,
    category: String,
    published_at: Option<Timestamp>,
    image_path: Option<String>,
    image_alt: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateSummary {
    slug: String,
    title: String,
    description: String,
    r#type: String,
    date: Option<String>,
    image: Option<String>,
    image_alt: Option<String>,
}

pub async fn show(request: Request) -> laravel::Result<Page> {
    // Same columns, filter and ordering as the PHP HomeController.
    let rows: Vec<UpdateRow> = db::table("updates")
        .select([
            "slug",
            "title",
            "description",
            "category",
            "published_at",
            "image_path",
            "image_alt",
        ])
        .filter(col("published_at").is_not_null() & col("published_at").le(laravel::now()))
        .order_by(col("published_at").desc())
        .order_by(col("id").desc())
        .get()
        .await?;

    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();

    let updates: Vec<UpdateSummary> = rows
        .into_iter()
        .map(|row| UpdateSummary {
            slug: row.slug,
            title: row.title,
            description: row.description,
            r#type: ucfirst(&row.category.replace('-', " ")),
            date: row
                .published_at
                .map(|at| at.to_zoned_datetime(TimeZone::UTC).strftime("%m.%Y").to_string()),
            image: row.image_path.map(|path| format!("{app_url}/{path}")),
            image_alt: row.image_alt,
        })
        .collect();

    let inquiry_sent = request
        .session()?
        .get::<bool>("inquiry_sent")
        .unwrap_or(false);

    Ok(inertia::render(
        "welcome",
        props! { updates => updates, inquirySent => inquiry_sent },
    ))
}

fn ucfirst(value: &str) -> String {
    let mut chars = value.chars();

    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
