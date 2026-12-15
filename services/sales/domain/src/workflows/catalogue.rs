use super::*;
pub struct EditOffer {
    pub product: String,
    pub name: String,
    pub unit: Unit,
    pub price: Decimal,
    pub published: bool,
    pub version: u64,
}
pub fn edit_offer(
    old: Option<Offer>,
    cmd: EditOffer,
    new_id: &str,
) -> Decision<Change<(String, Offer)>> {
    let EditOffer {
        product,
        name,
        unit,
        price,
        published,
        version,
    } = cmd;
    let price = Money::price(price).ok_or(Problem::InvalidOffer)?;
    let name = name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(Problem::InvalidOffer);
    }
    if old.as_ref().map_or(0, |o| o.version) != version || (old.is_none() && !product.is_empty()) {
        return Err(Problem::OfferChanged);
    }
    let product = if product.is_empty() {
        new_id.to_owned()
    } else {
        product
    };
    let image = old
        .as_ref()
        .map_or_else(|| "market".into(), |o| o.image.clone());
    let next = Offer {
        name: name.into(),
        unit,
        price,
        published,
        version: version + 1,
        image,
        previous: old.map(|o| o.price),
    };
    Ok(Change {
        next: (product.clone(), next),
        facts: vec![Fact::OfferChanged { product, published }],
    })
}
