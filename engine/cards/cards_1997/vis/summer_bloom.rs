// Generated from the card store by `just card header`: notes go below the end marker.
//! Summer Bloom {1}{G}
//! Sorcery
//!
//! You may play up to three additional lands this turn.
// End of the generated card header.
// Provisional (unread ed60b8f256a8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummerBloom
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(3),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();
