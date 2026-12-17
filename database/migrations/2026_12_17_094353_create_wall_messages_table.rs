use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wall_messages", |table| {
            table.id();
            table.string("name").length(50);
            table.string("lang").length(2);
            table.string("message").length(280);
            table.timestamps();
        })
        .await
}
