// Generated from the card store by `just card header`: notes go below the end marker.
//! Kris Mage {R}
//! Creature — Human Spellshaper, 1/1
//!
//! {R}, {T}, Discard a card: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 4b609e6cfbbb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrisMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
