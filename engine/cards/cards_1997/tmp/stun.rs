// Generated from the card store by `just card header`: notes go below the end marker.
//! Stun {1}{R}
//! Instant
//!
//! Target creature can't block this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread ebd15cf7ef18, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stun
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
