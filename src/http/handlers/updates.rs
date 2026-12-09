use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, tz::TimeZone};
use serde::Serialize;

use crate::models::Update;

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let update = Update::query()
        .filter(Update::slug.eq(slug.as_str()) & Update::published_at.le(laravel::now()))
        .first()
        .await?
        .or_abort(404)?;

    head::merge(Head::new().exact_title(format!("{} — NOISE / FORM", update.title)));

    let article = UpdateArticle {
        summary: UpdateSummary::new(
            update.slug,
            update.title,
            update.description,
            &update.category,
            update.published_at,
            update.image_path,
            update.image_alt,
        ),
        paragraphs: update.body.0,
    };

    Ok(inertia::render("updates/show", props! { article }))
}

#[derive(Serialize)]
struct UpdateArticle {
    #[serde(flatten)]
    summary: UpdateSummary,
    paragraphs: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UpdateSummary {
    slug: String,
    title: String,
    description: String,
    r#type: String,
    date: Option<String>,
    image: Option<String>,
    image_alt: Option<String>,
}

impl UpdateSummary {
    pub(super) fn new(
        slug: String,
        title: String,
        description: String,
        category: &str,
        published_at: Option<Timestamp>,
        image_path: Option<String>,
        image_alt: Option<String>,
    ) -> Self {
        let category = category.replace('-', " ");
        let mut chars = category.chars();
        let category_label = chars
            .next()
            .map(|first| first.to_uppercase().chain(chars).collect())
            .unwrap_or_default();
        let image = image_path.map(|path| {
            let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
            format!("{app_url}/{path}")
        });

        Self {
            slug,
            title,
            description,
            r#type: category_label,
            date: published_at.map(|at| at.to_zoned_datetime(TimeZone::UTC).strftime("%m.%Y").to_string()),
            image,
            image_alt,
        }
    }
}
