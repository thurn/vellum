// Generated from the card store by `just card header`: notes go below the end marker.
//! Auron, Venerated Guardian {3}{W}
//! Legendary Creature — Human Spirit Samurai, 2/5
//!
//! Vigilance
//! Shooting Star — Whenever Auron attacks, put a +1/+1 counter on it. When you do, exile target
//! creature defending player controls with power less than Auron's power until Auron leaves the
//! battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuronVeneratedGuardian
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&exile_until_this_leaves(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::Name),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Shooting Star")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
