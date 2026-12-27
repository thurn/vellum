// Generated from the card store by `just card header`: notes go below the end marker.
//! Rift Elemental {R}
//! Creature — Elemental, 1/1
//!
//! {1}{R}, Remove a time counter from a permanent you control or suspended card you own: This
//! creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiftElemental
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::remove_counter_from_permanent_or_suspended(
            CounterKind::Time,
        )],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELEMENTAL: &str = Card::RiftElemental;
    const TIMED: &str = Prop::Artifact;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling of 2007-05-01: the suspend ability goes on the stack above the Elemental's.
        Scenario::new("The last counter of a suspended card pays, and the card is cast first")
            .interaction(&[Card::RiftBolt])
            .battlefield(
                P0,
                &[ELEMENTAL, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[Card::RiftBolt])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.activates(ELEMENTAL, 0),
                stack(2),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::RiftBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.pt(ELEMENTAL, 1, 1),
                Resolve,
                ME.pt(ELEMENTAL, 3, 1),
            ]),
        Scenario::new("Its controller picks the permanent instead of the suspended card")
            .interaction(&[Card::RiftBolt])
            .battlefield(
                P0,
                &[ELEMENTAL, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .permanents(P0, &[Permanent::new(TIMED).counters(CounterKind::Time, 2)])
            .hand(P0, &[Card::RiftBolt])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.activates(ELEMENTAL, 0),
                ME.picks(TIMED),
                ME.counters(TIMED, CounterKind::Time, 1),
                stack(1),
                Resolve,
                ME.pt(ELEMENTAL, 3, 1),
                ME.has(Zone::Exile, Card::RiftBolt, 1),
            ]),
    ];
}
