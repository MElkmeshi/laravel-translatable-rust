use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("articles", |table| {
        table.id();
        for column in ["name", "other", "mutated", "derived", "meta"] {
            table.json(column);
        }
        table.string("slug");
    }).await
}
