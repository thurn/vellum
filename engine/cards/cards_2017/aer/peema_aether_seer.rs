// Generated from the card store by `just card header`: notes go below the end marker.
//! Peema Aether-Seer {3}{G}
//! Creature — Elf Druid, 3/2
//!
//! When this creature enters, you get an amount of {E} (energy counters) equal to the greatest
//! power among creatures you control.
//! Pay {E}{E}{E}: Target creature blocks this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeemaAetherSeer
    .abilities(&[
        when_enters(&Effect::AddPlayerCounters {
            player: you(),
            kind: CounterKind::Energy,
            count: Amount::Greatest(Stat::Power, &permanents(creature_you_control())),
        }),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(CounterKind::Energy, 3)]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksAnyIfAble(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
