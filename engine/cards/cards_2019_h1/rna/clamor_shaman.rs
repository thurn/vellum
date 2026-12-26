// Generated from the card store by `just card header`: notes go below the end marker.
//! Clamor Shaman {2}{R}
//! Creature — Goblin Shaman, 1/1
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Whenever this creature attacks, target creature an opponent controls can't block this turn.
// End of the generated card header.
// Provisional (unread 6e68adb4af00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClamorShaman
    .abilities(&[
        Ability::riot(),
        Ability::triggered(&Trigger::ATTACKS)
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
