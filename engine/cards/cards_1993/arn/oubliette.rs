// Generated from the card store by `just card header`: notes go below the end marker.
//! Oubliette {1}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, target creature phases out until this enchantment leaves the
//! battlefield. Tap that creature as it phases in this way. (Auras and Equipment phase out with it.
//! While permanents are phased out, they're treated as though they don't exist.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oubliette
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&phase_out_until_this_leaves_tapped(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OUBLIETTE: &str = Card::Oubliette;
    const SWAMP: &str = Card::Swamp;
    const THEIRS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // Rulings: "A creature phased out by Oubliette doesn't phase in during its controller's untap
        // step as normal", and permanents "that phase out with counters phase in with those
        // counters"s attached.
        Scenario::new("the creature phases in tapped, with its counters, as Oubliette leaves")
            .interaction(&[Card::Disenchant])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .hand(P0, &[OUBLIETTE])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .permanents(
                P1,
                &[Permanent::new(THEIRS).counters(CounterKind::PlusOne, 2)],
            )
            .hand(P1, &[Card::Disenchant])
            .library(P0, &[SWAMP; 4])
            .library(P1, &[Card::Plains; 4])
            .actions(&[
                ME.casts(OUBLIETTE),
                Resolve,
                Resolve,
                THEM.has(Zone::Battlefield, THEIRS, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has(Zone::Battlefield, THEIRS, 0),
                THEM.casts(Card::Disenchant),
                ME.has(Zone::Battlefield, OUBLIETTE, 0),
                THEM.tapped(THEIRS, 1),
                THEM.counters(THEIRS, CounterKind::PlusOne, 2),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(THEIRS, 0),
            ]),
        // "Abilities that trigger when a creature becomes tapped won't trigger when the creature
        // phases in tapped."
        Scenario::new("a creature that phases in tapped did not become tapped")
            .interaction(&[Card::Disenchant, Card::Fallowsage])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, Card::Fallowsage])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P0, &[OUBLIETTE])
            .hand(P1, &[Card::Disenchant])
            .library(P0, &[SWAMP; 4])
            .actions(&[
                ME.casts(OUBLIETTE),
                Resolve,
                Resolve,
                ME.passes(),
                THEM.casts(Card::Disenchant),
                ME.tapped(Card::Fallowsage, 1),
                stack(0),
            ]),
        // "If Oubliette leaves the battlefield before its triggered ability resolves, the target
        // creature won't be phased out or tapped."
        Scenario::new("nothing phases out or is tapped if Oubliette left first")
            .interaction(&[Card::Disenchant])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[Card::Plains, Card::Plains, THEIRS])
            .hand(P0, &[OUBLIETTE])
            .hand(P1, &[Card::Disenchant])
            .actions(&[
                ME.casts(OUBLIETTE),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Disenchant),
                THEM.has(Zone::Battlefield, THEIRS, 1),
                THEM.tapped(THEIRS, 0),
            ]),
        // P1's Oubliette takes P0's creature, and each of two keeps its own.
        Scenario::new("each of two Oubliettes of an opponent keeps its own creature")
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[Card::Disenchant])
            .battlefield(P0, &[THEIRS, Prop::Flier, Card::Plains, Card::Plains])
            .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[Card::Disenchant])
            .hand(P1, &[OUBLIETTE, OUBLIETTE])
            .actions(&[
                THEM.casts(OUBLIETTE),
                Resolve,
                THEM.targets(THEIRS),
                Resolve,
                THEM.casts(OUBLIETTE),
                Resolve,
                Resolve,
                ME.has(Zone::Battlefield, THEIRS, 0),
                ME.has(Zone::Battlefield, Prop::Flier, 0),
                THEM.passes(),
                ME.casts(Card::Disenchant),
                ME.targets(OUBLIETTE),
                THEM.controls(OUBLIETTE, 1),
                ME.has(Zone::Battlefield, THEIRS, 1),
                ME.has(Zone::Battlefield, Prop::Flier, 0),
            ]),
    ];
}
