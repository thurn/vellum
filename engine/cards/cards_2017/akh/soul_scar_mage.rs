// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul-Scar Mage {R}
//! Creature — Human Wizard, 1/2
//!
//! Prowess
//! If a source you control would deal noncombat damage to a creature an opponent controls, put that
//! many -1/-1 counters on that creature instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulScarMage
    .abilities(&[
        Ability::prowess(),
        Ability::replacing(&Replacement::damage_as_counters(
            &DamageMatch {
                source: Filter::Whose(&Players::You),
                to: Some(Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])))),
                combat: Some(false),
            },
            CounterKind::MinusOne,
        )),
    ])
    .card();
