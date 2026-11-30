use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("articles", |table| {
        table.id();
        for column in ["name", "other", "mutated", "derived", "meta"] {
            table.json(column);
        }
        table.string("slug");
    }).await
}
