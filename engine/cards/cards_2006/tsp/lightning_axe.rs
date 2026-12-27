// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Axe {R}
//! Instant
//!
//! As an additional cost to cast this spell, discard a card or pay {5}.
//! Lightning Axe deals 5 damage to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningAxe
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::discard(Filter::Any)),
        Cost::mana(mana("{5}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
