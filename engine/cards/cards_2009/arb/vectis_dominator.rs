// Generated from the card store by `just card header`: notes go below the end marker.
//! Vectis Dominator {1}{W}{B}
//! Artifact Creature — Human Wizard, 0/2
//!
//! {T}: Tap target creature unless its controller pays 2 life.
// End of the generated card header.
// Provisional (unread a1df445cbb33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VectisDominator
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&unless(
            &Effect::Tap(target()),
            its_controller(),
            Cost::of_parts(&[CostPart::Life(2)]),
        ))])
    .card();
