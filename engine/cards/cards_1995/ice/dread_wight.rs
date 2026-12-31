// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Wight {3}{B}{B}
//! Creature — Zombie, 3/4
//!
//! At end of combat, put a paralyzation counter on each creature blocking or blocked by this
//! creature and tap those creatures. Each of those creatures doesn't untap during its controller's
//! untap step for as long as it has a paralyzation counter on it. Each of those creatures gains
//! "{4}: Remove a paralyzation counter from this creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadWight
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)).effect(
            &sequence(&[
                add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Either, &this()),
                    ])),
                    CounterKind::Paralyzation,
                    1,
                ),
                Effect::Tap(those()),
                modify(
                    those(),
                    &[Modification::grant(0), Modification::grant(1)],
                    Duration::Indefinite,
                ),
            ]),
        ),
    ])
    .grants(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::Paralyzation),
        )),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&remove_counters(
            this(),
            CounterKind::Paralyzation,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
