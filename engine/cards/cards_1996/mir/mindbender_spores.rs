// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindbender Spores {2}{G}
//! Creature — Fungus Wall, 0/1
//!
//! Defender (This creature can't attack.)
//! Flying
//! Whenever this creature blocks a creature, put four fungus counters on that creature. The
//! creature gains "This creature doesn't untap during your untap step if it has a fungus counter on
//! it" and "At the beginning of your upkeep, remove a fungus counter from this creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindbenderSpores
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) }).effect(
            &sequence(&[
                add_counters(Objects::TriggeredOn, CounterKind::Fungus, 4),
                modify(
                    Objects::TriggeredOn,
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
            with_counter(CounterKind::Fungus),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&remove_counters(this(), CounterKind::Fungus, 1)),
    ])
    .card();
