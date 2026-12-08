use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("updates", |table| {
            table.id();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.string("slug").unique();
            table.string("title");
            table.text("description");
            table.string("category");
            table.json("body");
            table.string("image_path").nullable();
            table.string("image_alt").nullable();
            table.timestamp("published_at").nullable().index();
            table.timestamps();
        })
        .await
}
