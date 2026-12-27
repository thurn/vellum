// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Windreader {3}{U}{U}
//! Creature — Bird Soldier Wizard, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {1}{U}: Target player reveals the top card of their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenWindreader
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::player())
        .effect(&reveal(top_of_library(&target_player(), 1)))])
    .card();
