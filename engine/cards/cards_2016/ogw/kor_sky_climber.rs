// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Sky Climber {2}{W}
//! Creature — Kor Soldier Ally, 3/2
//!
//! {1}{W}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft a257f20a2a38: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorSkyClimber
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
