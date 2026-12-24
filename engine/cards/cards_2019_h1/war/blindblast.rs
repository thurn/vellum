// Generated from the card store by `just card header`: notes go below the end marker.
//! Blindblast {2}{R}
//! Instant
//!
//! Blindblast deals 1 damage to target creature. That creature can't block this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 84cf8c8ff87a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blindblast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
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
