// Generated from the card store by `just card header`: notes go below the end marker.
//! Sewer Rats {B}
//! Creature — Rat, 1/1
//!
//! {B}, Pay 1 life: This creature gets +1/+0 until end of turn. Activate no more than three times
//! each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::SewerRats
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(1)]))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ))
            .activate_three_times_each_turn(),
    ])
    .card();
