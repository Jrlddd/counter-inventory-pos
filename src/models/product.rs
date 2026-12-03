use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Product {
    pub id: i64,
    #[serde(skip)]
    pub owner_id: Option<i64>,
    pub name: String,
    pub category: String,
    pub unit: String,
    pub price_centavos: i64,
    pub price_basis: i64,
    pub stock: i64,
    pub low_stock: i64,
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
