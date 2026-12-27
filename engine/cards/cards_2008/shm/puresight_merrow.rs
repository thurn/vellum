// Generated from the card store by `just card header`: notes go below the end marker.
//! Puresight Merrow {W/U}{W/U}
//! Creature — Merfolk Wizard, 2/2
//!
//! {W/U}, {Q}: Look at the top card of your library. You may exile that card. ({Q} is the untap
//! symbol.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PuresightMerrow
    .abilities(&[
        Ability::activated(Cost::of(mana("{W/U}"), &[CostPart::UNTAP]))
            .effect(&sequence(&[
                look_at(you(), top_of_library(&you(), 1)),
                may(you(), &exile(those())),
            ])),
    ])
    .card();
