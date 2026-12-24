// Generated from the card store by `just card header`: notes go below the end marker.
//! Smelt-Ward Minotaur {2}{R}
//! Creature — Minotaur Warrior, 2/3
//!
//! Whenever you cast an instant or sorcery spell, target creature an opponent controls can't block
//! this turn.
// End of the generated card header.
// Provisional (unread b627c5799897, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmeltWardMinotaur
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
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
