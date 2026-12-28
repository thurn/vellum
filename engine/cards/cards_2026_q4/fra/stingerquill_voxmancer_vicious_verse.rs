// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingerquill Voxmancer {B/R}
//! Creature — Goblin Sorcerer, 1/2
//!
//! At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared. (While
//! it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Vicious Verse {B/R}
//! Sorcery
//!
//! Vicious Verse deals 1 damage to target opponent.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared."
const PREPARES: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
    .only_if(&Condition::Not(&Condition::Is(this(), prepared())))
    .effect(&prepare(this()));

pub static CARD: CardDef = card_with_shape(
    Card::StingerquillVoxmancerViciousVerse,
    PrintedShape::StingerquillVoxmancer,
    &[
        Printed::StingerquillVoxmancer
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
            .abilities(&[PREPARES]),
        Printed::ViciousVerse.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::StingerquillVoxmancerViciousVerse;
    const VERSE: &str = "Vicious Verse";

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Vicious Verse, prepared in your upkeep, deals 1 damage to the opponent")
        .battlefield(P0, &[SELF, Card::Swamp])
        .library(P0, &[Card::Swamp, Card::Swamp])
        .library(P1, &[Card::Swamp, Card::Swamp])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Exile, VERSE, 1),
            ME.casts_face(VERSE, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Exile, VERSE, 0),
            THEM.life(19),
            ME.life(20),
        ])];
}
