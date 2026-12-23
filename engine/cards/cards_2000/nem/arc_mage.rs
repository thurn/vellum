// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Mage {2}{R}
//! Creature — Human Spellshaper, 2/2
//!
//! {2}{R}, {T}, Discard a card: This creature deals 2 damage divided as you choose among one or two
//! targets.
// End of the generated card header.
// Phase draft 588fe4e196c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::any_target().range(1, 2))
    .effect(&deal_divided(2))])
    .card();
