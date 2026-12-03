use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("products", |t| {
        t.id();
        t.string("name");
        t.string("category");
        t.enumeration("unit", ["item", "gram"]);
        t.big_integer("price_centavos");
        t.big_integer("price_basis");
        t.big_integer("stock");
        t.big_integer("low_stock");
        t.boolean("active").default(true);
        t.timestamps();
    }).await?;
    tx.schema().create("sales", |t| {
        t.id();
        t.string("checkout_key").unique();
        t.big_integer("total_centavos");
        t.big_integer("cash_centavos");
        t.jsonb("items");
        t.timestamps();
    }).await?;
    tx.schema().create("stock_movements", |t| {
        t.id();
        t.foreign_id("product_id").constrained();
        t.big_integer("quantity");
        t.string("reason");
        t.timestamps();
    }).await
}
