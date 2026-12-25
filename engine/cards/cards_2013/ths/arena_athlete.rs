// Generated from the card store by `just card header`: notes go below the end marker.
//! Arena Athlete {1}{R}
//! Creature — Human, 2/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, target creature an opponent
//! controls can't block this turn.
// End of the generated card header.
// Provisional (unread 8d579e293937, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArenaAthlete
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
