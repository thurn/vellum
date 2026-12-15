// Generated from the card store by `just card header`: notes go below the end marker.
//! Hewed Stone Retainers {3}
//! Artifact Creature — Golem, 4/4
//!
//! Cast this spell only if you've cast another spell this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HewedStoneRetainers
    .cast_only_if(&Condition::CAST_ANOTHER_SPELL_THIS_TURN)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RETAINERS: &str = Card::HewedStoneRetainers;
    const FIRST: &str = Prop::ColorlessCreature;
    const ELF: &str = Card::BloodbraidElf;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[RETAINERS, FIRST])
        .battlefield(P0, &[Card::Island; 3]);

    const fn can_cast(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: RETAINERS,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("An opponent's spell does not let you cast the Retainers")
            .hand(P1, &[Prop::FlashCreature])
            .battlefield(P1, &[Card::Swamp; 3])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                can_cast(false),
                ME.passes(),
                THEM.casts(Prop::FlashCreature),
                THEM.controls(Prop::FlashCreature, 1),
                can_cast(false),
                ME.casts(FIRST),
                Resolve,
                ME.casts(RETAINERS),
                Resolve,
                ME.controls(RETAINERS, 1),
            ]),
        BASE.titled("Bloodbraid Elf is still on the stack when cascade casts the Retainers")
            .interaction(&[ELF])
            .hand(P0, &[ELF])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Forest, Card::Forest, Card::Forest],
            )
            .library(P0, &[RETAINERS])
            .actions(&[
                ME.casts(ELF),
                stack(2),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, RETAINERS),
                stack(2),
                Resolve,
                ME.controls(RETAINERS, 1),
                ME.controls(ELF, 0),
                Resolve,
                ME.controls(ELF, 1),
            ]),
        BASE.titled("Your countered spell still lets you cast the Retainers")
            .hand(P1, &[Prop::Instant])
            .battlefield(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(FIRST),
                THEM.casts(Prop::Instant),
                ME.has(Zone::Graveyard, FIRST, 1),
                ME.casts(RETAINERS),
                Resolve,
                ME.controls(RETAINERS, 1),
            ]),
        BASE.titled("The Retainers require another spell on your next turn")
            .at(1, P0, TurnStep::PostcombatMain)
            .library(P0, &[FIRST, Card::Island])
            .actions(&[
                ME.casts(FIRST),
                Resolve,
                can_cast(true),
                advance_to(3, TurnStep::PrecombatMain),
                can_cast(false),
                ME.casts(FIRST),
                Resolve,
                ME.casts(RETAINERS),
                Resolve,
                ME.controls(RETAINERS, 1),
            ]),
    ];
}
