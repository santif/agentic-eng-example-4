//! SQL codecs for the shared commercial vocabulary.
use anyhow::Result;
use messages::{Decimal, Money, Terms, Unit};
use sqlx::{Row, postgres::PgRow};

pub fn unit_name(unit: Unit) -> &'static str {
    match unit {
        Unit::Each => "each",
        Unit::Kg => "kg",
    }
}
pub fn unit(row: &PgRow) -> Result<Unit> {
    match row.try_get("unit")? {
        "each" => Ok(Unit::Each),
        "kg" => Ok(Unit::Kg),
        _ => anyhow::bail!("Unknown sales unit"),
    }
}
// The binary NUMERIC codec can return extra trailing zeros. Validate before
// restoring the two decimal places expected in views and events.
pub fn price(row: &PgRow, column: &str) -> Result<Option<Decimal>> {
    row.try_get::<Option<Decimal>, _>(column)?
        .map(|value| {
            Money::price(value)
                .map(Money::into_decimal)
                .ok_or_else(|| anyhow::anyhow!("Invalid stored price in {column}"))
        })
        .transpose()
}
pub fn terms(row: &PgRow) -> Result<Terms> {
    Ok(Terms {
        name: row.try_get("name")?,
        unit: unit(row)?,
        price: price(row, "price")?.ok_or_else(|| anyhow::anyhow!("Missing line price"))?,
        requested: row.try_get("requested")?,
        advance: row.try_get("advance")?,
    })
}
pub fn version(row: &PgRow, field: &str) -> Result<u64> {
    Ok(row.try_get::<i64, _>(field)?.try_into()?)
}
