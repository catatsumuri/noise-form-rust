use laravel::db;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Update {
    pub id: u64,
    pub user_id: u64,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub body: db::Json<Vec<String>>,
    pub image_path: Option<String>,
    pub image_alt: Option<String>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
