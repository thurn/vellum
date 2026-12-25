// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundersong Trumpeter {R}{W}
//! Creature — Human Soldier, 2/1
//!
//! {T}: Target creature can't attack or block this turn.
// End of the generated card header.
// Provisional (unread 9bb8c3243830, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThundersongTrumpeter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
