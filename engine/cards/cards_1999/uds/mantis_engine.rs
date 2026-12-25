// Generated from the card store by `just card header`: notes go below the end marker.
//! Mantis Engine {5}
//! Artifact Creature — Insect, 3/3
//!
//! {2}: This creature gains flying until end of turn. (It can't be blocked except by creatures with
//! flying or reach.)
//! {2}: This creature gains first strike until end of turn. (It deals combat damage before
//! creatures without first strike.)
// End of the generated card header.
// Provisional (unread 377579fdffd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MantisEngine
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
