use super::updates::UpdateSummary;
use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;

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

    let updates: Vec<UpdateSummary> = rows
        .into_iter()
        .map(|row| {
            UpdateSummary::new(
                row.slug,
                row.title,
                row.description,
                &row.category,
                row.published_at,
                row.image_path,
                row.image_alt,
            )
        })
        .collect();

    let inquiry_sent = request.session()?.get::<bool>("inquiry_sent").unwrap_or(false);

    head::merge(Head::new().exact_title("NOISE / FORM — Creative Technology Studio"));

    Ok(inertia::render(
        "welcome",
        props! { updates => updates, inquirySent => inquiry_sent },
    ))
}
