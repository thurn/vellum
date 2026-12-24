// Generated from the card store by `just card header`: notes go below the end marker.
//! Kris Mage {R}
//! Creature — Human Spellshaper, 1/1
//!
//! {R}, {T}, Discard a card: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 4b609e6cfbbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrisMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
