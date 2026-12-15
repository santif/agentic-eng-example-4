use super::*;
pub enum BasketCommand {
    SetBasketQuantity {
        product: String,
        quantity: Decimal,
        version: u64,
    },
    RefreshTerms {
        version: u64,
    },
    PlaceOrder {
        version: u64,
        advance: bool,
    },
}
pub struct Checkout {
    pub basket: Basket,
    pub order: Option<(OrderId, Order)>,
}

pub trait OfferLookup {
    fn find(&self, id: &str) -> Option<&Offer>;
}
impl OfferLookup for Lines<Offer> {
    fn find(&self, id: &str) -> Option<&Offer> {
        self.get(id)
    }
}
fn available<'a>(offers: &'a dyn OfferLookup, id: &str) -> Decision<&'a Offer> {
    offers
        .find(id)
        .filter(|o| o.published)
        .ok_or(Problem::Unavailable)
}
fn validate_terms(basket: &Basket, offers: &dyn OfferLookup) -> Decision<()> {
    if basket.lines.is_empty() {
        return Err(Problem::EmptyBasket);
    }
    for (id, t) in &basket.lines {
        let o = available(offers, id)?;
        if o.price.as_decimal() != &t.price || o.unit != t.unit || o.name != t.name {
            return Err(Problem::TermsChanged);
        }
    }
    Ok(())
}
fn place_order(
    mut lines: Lines<Terms>,
    customer: String,
    advance: bool,
    placed: DecisionTime,
) -> Order {
    for t in lines.values_mut() {
        t.advance = advance && t.unit == Unit::Kg
    }
    Order {
        customer,
        lines,
        placed: placed.0,
        proposals: Lines::new(),
        packed: Lines::new(),
        stage: OrderStage::Preparing,
    }
}
pub fn change_basket(
    mut basket: Basket,
    offers: &dyn OfferLookup,
    actor: &str,
    cmd: BasketCommand,
    now: DecisionTime,
    id: &str,
) -> Decision<Change<Checkout>> {
    use BasketCommand::*;
    let expected = match &cmd {
        SetBasketQuantity { version, .. }
        | RefreshTerms { version }
        | PlaceOrder { version, .. } => *version,
    };
    if basket.version != expected {
        return Err(Problem::BasketChanged);
    }
    basket.version += 1;
    match cmd {
        SetBasketQuantity {
            product, quantity, ..
        } => {
            if quantity == 0 {
                basket.lines.remove(&product);
            } else {
                let o = available(offers, &product)?;
                let requested = Quantity::measured(o.unit, quantity)
                    .ok_or(Problem::InvalidQuantity)?
                    .into_decimal();
                basket.lines.insert(
                    product,
                    Terms {
                        name: o.name.clone(),
                        unit: o.unit,
                        price: o.price.as_decimal().clone(),
                        requested,
                        advance: false,
                    },
                );
            }
        }
        RefreshTerms { .. } => {
            for (product, terms) in &mut basket.lines {
                let o = available(offers, product)?;
                if o.unit != terms.unit {
                    return Err(Problem::UnitChanged);
                }
                terms.price = o.price.as_decimal().clone();
                terms.name = o.name.clone();
            }
        }
        PlaceOrder { advance, .. } => {
            validate_terms(&basket, offers)?;
            let order = place_order(
                std::mem::take(&mut basket.lines),
                actor.into(),
                advance,
                now,
            );
            let fact = Fact::OrderPlaced {
                order: id.into(),
                customer: actor.into(),
                lines: order.lines.clone(),
            };
            return Ok(Change {
                next: Checkout {
                    basket,
                    order: Some((OrderId(id.into()), order)),
                },
                facts: vec![fact],
            });
        }
    }
    Ok(Change {
        next: Checkout {
            basket,
            order: None,
        },
        facts: vec![Fact::BasketChanged {
            customer: actor.into(),
        }],
    })
}
