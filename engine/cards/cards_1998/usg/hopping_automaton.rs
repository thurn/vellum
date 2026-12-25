// Generated from the card store by `just card header`: notes go below the end marker.
//! Hopping Automaton {3}
//! Artifact Creature — Construct, 2/2
//!
//! {0}: This creature gets -1/-1 and gains flying until end of turn.
// End of the generated card header.
// Provisional (unread cf9ad8571a56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoppingAutomaton
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(-1, -1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
