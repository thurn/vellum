// Generated from the card store by `just card header`: notes go below the end marker.
//! Plasma Jockey {3}{R}
//! Creature — Lizard Warrior, 3/1
//!
//! Whenever this creature attacks, target creature an opponent controls can't block this turn.
//! Blitz {2}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread 8acccb514eb1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlasmaJockey
    .abilities(&[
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
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
