// Generated from the card store by `just card header`: notes go below the end marker.
//! Prompto Argentum {1}{R}
//! Legendary Creature — Human Scout, 2/2
//!
//! Haste
//! Selfie Shot — Whenever you cast a noncreature spell, if at least four mana was spent to cast it,
//! create a Treasure token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const FOUR_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::PromptoArgentum
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&FOUR_MANA)
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Selfie Shot")])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PROMPTO: &str = Card::PromptoArgentum;
    const FOUR: &str = Card::Concentrate;
    const THREE: &str = Card::Divination;
    const CREATURE: &str = Card::AirElemental;
    const WHITE: &str = Prop::Sorcery;
    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Only your noncreature spells that took four mana make Prompto's Treasures",
    )
    .interaction(&[FOUR, THREE, CREATURE])
    .battlefield(
        P0,
        &[
            PROMPTO,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .battlefield(P1, &[Card::Island; 4])
    .hand(P0, &[FOUR, FOUR, THREE, CREATURE, WHITE])
    .hand(P1, &[FOUR])
    .library(P0, &[Card::Island; 30])
    .library(P1, &[Card::Island; 30])
    .actions(&[
        ME.casts(FOUR),
        stack(2),
        Resolve,
        ME.controls(TREASURE, 1),
        Resolve,
        ME.casts(FOUR),
        stack(2),
        Resolve,
        Resolve,
        ME.controls(TREASURE, 2),
        ME.casts(THREE),
        stack(1),
        Resolve,
        ME.controls(TREASURE, 2),
        ME.casts(CREATURE),
        stack(1),
        Resolve,
        ME.controls(TREASURE, 2),
        // Only a Treasure can pay this {W}, and it makes no more than that.
        ME.casts(WHITE),
        ME.targets(CREATURE),
        ME.mana(ManaColor::White, 0),
        Resolve,
        ME.controls(TREASURE, 1),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(FOUR),
        stack(1),
        Resolve,
        ME.controls(TREASURE, 1),
    ])];
}
