// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Mage {2}{R}
//! Creature — Human Spellshaper, 2/2
//!
//! {2}{R}, {T}, Discard a card: This creature deals 2 damage divided as you choose among one or two
//! targets.
// End of the generated card header.
// Provisional (unread 588fe4e196c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::any_target().range(1, 2))
    .effect(&deal_divided(2))])
    .card();
