// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Simulacrum {4}
//! Artifact Creature — Soldier, 2/4
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {1}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 61c1427fcd95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviSimulacrum
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
