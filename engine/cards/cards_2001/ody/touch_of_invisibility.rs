// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch of Invisibility {3}{U}
//! Sorcery
//!
//! Target creature can't be blocked this turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 7d4f3a08223a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TouchOfInvisibility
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
