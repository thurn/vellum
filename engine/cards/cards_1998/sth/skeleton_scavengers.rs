// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeleton Scavengers {2}{B}
//! Creature — Skeleton, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! Pay {1} for each +1/+1 counter on this creature: Regenerate this creature. When it regenerates
//! this way, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletonScavengers
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::part(&CostPart::GenericMana(&Amount::Counters(
            Objects::This,
            CounterKind::PlusOne,
        ))))
        .effect(&regenerate_then(this(), 2)),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKELETON: &str = Card::SkeletonScavengers;

    const GROWN: &[Permanent] = &[Permanent::new(SKELETON).counters(CounterKind::PlusOne, 1)];

    const fn board(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::Murder, Card::LightningBolt])
            .permanents(P0, GROWN)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Plains])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Prop::Regeneration])
            .hand(P1, &[Card::Murder, Card::Murder, Card::LightningBolt])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Two activations make two shields, and using one adds one counter.
        board("each shield used adds one counter").actions(&[
            ME.activates(SKELETON, 1),
            Resolve,
            ME.activates(SKELETON, 1),
            Resolve,
            ME.passes(),
            THEM.casts(Card::Murder),
            Resolve,
            ME.controls(SKELETON, 1),
            ME.counters(SKELETON, CounterKind::PlusOne, 1),
            Resolve,
            ME.counters(SKELETON, CounterKind::PlusOne, 2),
            ME.passes(),
            THEM.casts(Card::Murder),
            Resolve,
            Resolve,
            ME.counters(SKELETON, CounterKind::PlusOne, 3),
        ]),
        // A shield from another spell adds none.
        board("another shield adds no counter").actions(&[
            ME.activates(SKELETON, 1),
            Resolve,
            ME.casts(Prop::Regeneration),
            Resolve,
            ME.passes(),
            THEM.casts(Card::LightningBolt),
            THEM.targets(SKELETON),
            Resolve,
            ME.answers(DecisionKind::ChooseObject, Pick::Done),
            ME.controls(SKELETON, 1),
            stack(0),
            ME.passes(),
            THEM.casts(Card::Murder),
            Resolve,
            Resolve,
            ME.counters(SKELETON, CounterKind::PlusOne, 2),
        ]),
        board("its own shield adds a counter beside another").actions(&[
            ME.activates(SKELETON, 1),
            Resolve,
            ME.casts(Prop::Regeneration),
            Resolve,
            ME.passes(),
            THEM.casts(Card::LightningBolt),
            THEM.targets(SKELETON),
            Resolve,
            ME.picks(SKELETON),
            Resolve,
            ME.counters(SKELETON, CounterKind::PlusOne, 2),
        ]),
        // Its shield counter is one more effect that would replace the destruction, and its
        // controller chooses between them (CR 616.1).
        Scenario::new("its shield is chosen apart from its shield counter")
            .interaction(&[Card::Murder, Card::BoonOfSafety])
            .permanents(P0, GROWN)
            .battlefield(P0, &[Card::Swamp, Card::Plains])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::BoonOfSafety])
            .hand(P1, &[Card::Murder])
            .actions(&[
                ME.casts(Card::BoonOfSafety),
                Resolve,
                ME.done_picking(),
                ME.activates(SKELETON, 1),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Murder),
                Resolve,
                ME.answers(DecisionKind::ChooseObject, Pick::Done),
                Resolve,
                ME.counters(SKELETON, CounterKind::PlusOne, 2),
                ME.counters(SKELETON, CounterKind::Shield, 1),
            ]),
    ];
}
