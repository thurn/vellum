// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammer Mage {1}{R}
//! Creature — Human Spellshaper, 1/1
//!
//! {X}{R}, {T}, Discard a card: Destroy all artifacts with mana value X or less.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        mana_value_at_most_x(),
    ]))))])
    .card();
