// Generated from the card store by `just card header`: notes go below the end marker.
//! Hog-Monkey {2}{B}
//! Creature — Boar Monkey, 3/2
//!
//! At the beginning of combat on your turn, target creature you control with a +1/+1 counter on it
//! gains menace until end of turn. (It can't be blocked except by two or more creatures.)
//! Exhaust — {5}: Put two +1/+1 counters on this creature. (Activate each exhaust ability only
//! once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HogMonkey
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{5}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        ))
        .exhaust(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
