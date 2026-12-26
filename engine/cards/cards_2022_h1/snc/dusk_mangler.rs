// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Mangler {5}{B}{B}
//! Creature — Horror, 5/4
//!
//! As an additional cost to cast this spell, sacrifice a creature, discard a card, or pay 4 life.
//! When this creature enters, each opponent sacrifices a creature of their choice, discards a card,
//! and loses 4 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskMangler
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::sacrifice(creature())),
        Cost::part(&CostPart::discard(Filter::Any)),
        Cost::part(&CostPart::Life(4)),
    ])])
    .abilities(&[when_enters(&sequence(&[
        sacrifice_chosen(each_opponent(), creature(), 1),
        discard(each_opponent(), 1),
        lose_life(each_opponent(), 4),
    ]))])
    .wordings(&[
        Wording::of(0).joined(&[vellum_card::Join::AndShared, vellum_card::Join::AndShared])
    ])
    .card();
