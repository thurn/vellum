// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Cycle {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, forage or pay {B}. (To forage, exile three cards from
//! your graveyard or sacrifice a Food.)
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedTheCycle
    .additional_cost(&[CostPart::OneOf(&[
        Cost::FORAGE_EXILE,
        Cost::FORAGE_SACRIFICE,
        Cost::mana(mana("{B}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&destroy(target()))])
    .card();
