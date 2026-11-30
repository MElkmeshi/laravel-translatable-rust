use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("news_items", |table| {
        table.id();
        table.json("name");
        table.json("meta");
    }).await
}
