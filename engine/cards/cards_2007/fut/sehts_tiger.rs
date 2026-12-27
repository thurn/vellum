// Generated from the card store by `just card header`: notes go below the end marker.
//! Seht's Tiger {2}{W}{W}
//! Creature — Cat, 3/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, you gain protection from the color of your choice until end of turn.
//! (You can't be targeted, dealt damage, or enchanted by anything of the chosen color.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SehtsTiger
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::PlayerProtection(Protection::ChosenColor),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();
