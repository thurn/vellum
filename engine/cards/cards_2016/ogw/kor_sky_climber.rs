// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Sky Climber {2}{W}
//! Creature — Kor Soldier Ally, 3/2
//!
//! {1}{W}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread a257f20a2a38, rulings, ui): `just set debt` says what is left to settle.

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
