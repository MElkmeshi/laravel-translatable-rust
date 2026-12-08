use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("news_items", |table| {
        table.id();
        table.json("name");
        table.json("meta");
    }).await
}
