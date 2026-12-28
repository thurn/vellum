// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallway Heckler {2}{R}
//! Creature — Elemental Sorcerer, 2/3
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! {T}, Discard a card: Draw a card.
//!
//! Vicious Verse {B/R}
//! Sorcery
//!
//! Vicious Verse deals 1 damage to target opponent.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HallwayHecklerViciousVerse,
    PrintedShape::HallwayHeckler,
    &[
        Printed::HallwayHeckler.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::activated(Cost::of_parts(&[
                CostPart::TAP,
                CostPart::discard(Filter::Any),
            ]))
            .effect(&draw(you(), 1)),
        ]),
        Printed::ViciousVerse.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::HallwayHecklerViciousVerse;
    const HECKLER: &str = "Hallway Heckler";
    const VERSE: &str = "Vicious Verse";
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Vicious Verse damages only the opponent it targets")
        .seats(3)
        .hand(P0, &[SELF])
        .battlefield(P0, &[MOUNTAIN; 4])
        .actions(&[
            ME.casts(HECKLER),
            Resolve,
            ME.casts_face(VERSE, FaceIx::BACK),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.has(Zone::Exile, VERSE, 0),
            THEM.life(20),
            Player(P2).life(19),
        ])];
}
