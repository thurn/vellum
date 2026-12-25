// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror-Shield Hoplite {R}{W}
//! Creature — Human Soldier, 2/2
//!
//! Vigilance
//! Whenever a creature you control becomes the target of a backup ability, copy that ability. You
//! may choose new targets for the copy. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorShieldHoplite
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::becomes_target_of_backup(vellum_card::Subject::A(
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        )))
        .effect(&copy_spell(Objects::TriggeredOn))
        .triggers_once_each_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOPLITE: &str = Card::MirrorShieldHoplite;
    const BACKUP: &str = Card::ConsumingAetherborn;
    const LAND: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mirror-Shield Hoplite copies a backup ability with a new target")
            .interaction(&[BACKUP])
            .battlefield(P0, &[HOPLITE, Prop::Vanilla, LAND, LAND, LAND, LAND])
            .hand(P0, &[BACKUP])
            .actions(&[
                ME.casts(BACKUP),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.targets(HOPLITE),
                Resolve,
                Resolve,
                ME.counters(HOPLITE, CounterKind::PlusOne, 1),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("A backup ability targeting an opponent's creature is not copied")
            .interaction(&[BACKUP])
            .battlefield(P0, &[HOPLITE, LAND, LAND, LAND, LAND])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[BACKUP])
            .actions(&[
                ME.casts(BACKUP),
                Resolve,
                ME.targets(Prop::Vanilla),
                stack(1),
                Resolve,
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Mirror-Shield Hoplite copies a backup ability countered in response")
            .interaction(&[BACKUP, Card::Stifle])
            .battlefield(
                P0,
                &[HOPLITE, Prop::Vanilla, LAND, LAND, LAND, LAND, Card::Island],
            )
            .hand(P0, &[BACKUP, Card::Stifle])
            .actions(&[
                ME.casts(BACKUP),
                Resolve,
                ME.targets(Prop::Vanilla),
                ME.casts(Card::Stifle),
                ME.targets(BACKUP),
                Resolve,
                stack(1),
                Resolve,
                ME.targets(HOPLITE),
                Resolve,
                ME.counters(HOPLITE, CounterKind::PlusOne, 1),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
    ];
}
