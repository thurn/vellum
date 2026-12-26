// Generated from the card store by `just card header`: notes go below the end marker.
//! Out of Time {1}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, untap all creatures, then those creatures phase out until this
//! enchantment leaves the battlefield. Put a time counter on this enchantment for each creature
//! that phased out this way.
//! Vanishing (At the beginning of your upkeep, remove a time counter from this enchantment. When
//! the last is removed, sacrifice it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All creatures" is named twice, because untapping acts on only the creatures that were tapped.
const ALL_CREATURES: Objects = permanents(creature());

pub static CARD: CardDef = Printed::OutOfTime
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Untap(ALL_CREATURES),
            phase_out_until_this_leaves(ALL_CREATURES),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Time,
                count: that_many(),
            },
        ])),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OUT: &str = Card::OutOfTime;
    const DISENCHANT: &str = Card::Disenchant;

    /// P0 holds Out of Time, with cards for both players to draw.
    const fn holding_it(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[OUT])
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Plains; 4])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // A ruling: "A creature phased out by Out of Time doesn't phase in during its
        // controller's untap step as normal." It does at once as Out of Time leaves.
        holding_it("creatures phased out until it leaves stay out through their untap step")
            .interaction(&[DISENCHANT])
            .hand(P1, &[DISENCHANT])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Prop::Vanilla],
            )
            .battlefield(P1, &[Card::Plains, Card::Plains, Prop::Flier])
            .actions(&[
                ME.casts(OUT),
                Resolve,
                Resolve,
                ME.has(Zone::Battlefield, Prop::Vanilla, 0),
                THEM.has(Zone::Battlefield, Prop::Flier, 0),
                ME.counters(OUT, CounterKind::Time, 2),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has(Zone::Battlefield, Prop::Flier, 0),
                THEM.casts(DISENCHANT),
                Resolve,
                ME.has(Zone::Battlefield, OUT, 0),
                ME.has(Zone::Battlefield, Prop::Vanilla, 1),
                THEM.has(Zone::Battlefield, Prop::Flier, 1),
            ]),
        // The last time counter goes in P0's upkeep, so the creature phases in after that turn's
        // untap step. [CR 702.26d]: "Effects that check a phased-in permanent's history won't
        // treat the phasing event as having caused the permanent to leave or enter the
        // battlefield or its controller's control." So it can attack that turn.
        //
        // [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
        holding_it("a creature that phases in as vanishing ends can attack that turn")
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Prop::Vanilla],
            )
            .actions(&[
                ME.casts(OUT),
                Resolve,
                Resolve,
                ME.counters(OUT, CounterKind::Time, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, OUT, 1),
                ME.has(Zone::Battlefield, Prop::Vanilla, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.tapped(Prop::Vanilla, 1),
            ]),
        // A ruling: "If Out of Time leaves the battlefield before its enter the battlefield
        // trigger resolves, creatures will untap, but they won't phase out."
        holding_it("nothing phases out if it left before its ability resolves")
            .interaction(&[DISENCHANT])
            .hand(P1, &[DISENCHANT])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Prop::Vanilla],
            )
            .battlefield(P1, &[Card::Plains, Card::Plains, Prop::Flier])
            .actions(&[
                ME.casts(OUT),
                Resolve,
                ME.passes(),
                THEM.casts(DISENCHANT),
                Resolve,
                ME.has(Zone::Graveyard, OUT, 1),
                ME.has(Zone::Battlefield, Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 0),
                THEM.has(Zone::Battlefield, Prop::Flier, 1),
            ]),
    ];
}
