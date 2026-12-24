// Generated from the card store by `just card header`: notes go below the end marker.
//! Plagued Rusalka {B}
//! Creature — Spirit, 1/1
//!
//! {B}, Sacrifice a creature: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread cec2edb27339, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaguedRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
