// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrophobia {1}{R}
//! Sorcery
//!
//! Pyrophobia deals 3 damage to target creature. Cowards can't block this turn.
// End of the generated card header.
// Provisional (unread 8e3e100dbc05, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyrophobia
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(permanents(Filter::Subtype(Subtype::Coward))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
