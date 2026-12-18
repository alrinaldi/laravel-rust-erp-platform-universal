use laravel::db::Transaction;
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    laravel::db::query!(tx, "CREATE TABLE probe_module_table (id int primary key)").statement().await?;
    Ok(())
}
