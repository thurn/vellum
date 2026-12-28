// Generated from the card store by `just card header`: notes go below the end marker.
//! Seven of Nine, Tertiary Adjunct {2}{U}
//! Legendary Artifact Creature — Borg, 1/4
//!
//! That Is Irrelevant — {T}: Draw a card, then discard a card. When you discard a nonland card this
//! way, put two charge counters on up to one target artifact.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_DISCARDED: Objects =
    Objects::Matching(&Objects::Those, Filter::Not(&Filter::Types(Types::LAND)));

pub static CARD: CardDef = Printed::SevenOfNineTertiaryAdjunct
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            reflexive(
                Condition::Compare(
                    Amount::Count(&NONLAND_DISCARDED),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                1,
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to(
                1,
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&add_counters(target(), CounterKind::Charge, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Seven of Nine charges an artifact for a nonland discard")
                .battlefield(P0, &[Card::SevenOfNineTertiaryAdjunct, Prop::Artifact])
                .library(P0, &[Prop::Vanilla, Card::Island])
                .actions(&[
                    ME.activates(Card::SevenOfNineTertiaryAdjunct, 0),
                    Resolve,
                    ME.target_count(1),
                    ME.targets(Prop::Artifact),
                    Resolve,
                    ME.counters(Prop::Artifact, CounterKind::Charge, 2),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ]),
        ];
}
