// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Arcane Strategist {4}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 4
//!
//! Whenever you draw your second card each turn, put a +1/+1 counter on target creature you
//! control.
//! +1: Draw a card.
//! −7: Creatures you control can't be blocked this turn.
// End of the generated card header.
// Provisional (unread b0488c46ef8f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaceArcaneStrategist
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::loyalty(1)).effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(-7)).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
