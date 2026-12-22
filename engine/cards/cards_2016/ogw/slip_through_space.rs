// Generated from the card store by `just card header`: notes go below the end marker.
//! Slip Through Space {U}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Target creature can't be blocked this turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 2b4c9cb18ed3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlipThroughSpace
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
