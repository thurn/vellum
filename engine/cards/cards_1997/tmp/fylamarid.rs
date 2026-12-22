// Generated from the card store by `just card header`: notes go below the end marker.
//! Fylamarid {1}{U}{U}
//! Creature — Squid Beast, 1/3
//!
//! Flying
//! This creature can't be blocked by blue creatures.
//! {U}: Target creature becomes blue until end of turn.
// End of the generated card header.
// Phase draft ef8baf1cf457: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fylamarid
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Colors(Colors::BLUE)),
        )),
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::BLUE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
