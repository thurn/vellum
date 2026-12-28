// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiplash Wordsmith {3}{B/R}
//! Creature — Vampire Sorcerer, 3/3
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! As long as an opponent was dealt noncombat damage this turn, this creature has flying and haste.
//!
//! Vicious Verse {B/R}
//! Sorcery
//!
//! Vicious Verse deals 1 damage to target opponent.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WhiplashWordsmithViciousVerse,
    PrintedShape::WhiplashWordsmith,
    &[
        Printed::WhiplashWordsmith.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Tally(
                        Players::EachOpponent,
                        Tally::NoncombatDamageTaken,
                        Span::ThisTurn,
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                )),
                modifications: &[Modification::AddKeywords(
                    Keywords::FLYING.union(Keywords::HASTE),
                )],
            }),
        ]),
        Printed::ViciousVerse.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::WhiplashWordsmithViciousVerse;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vicious Verse gives Whiplash Wordsmith haste for that turn")
                .hand(P0, &[CARD_NAME])
                .battlefield(P0, &[Card::Swamp; 5])
                .actions(&[
                    ME.casts("Whiplash Wordsmith"),
                    Resolve,
                    ME.casts_face("Vicious Verse", FaceIx::BACK),
                    Resolve,
                    THEM.life(19),
                    ME.passes(),
                    ME.attacks_with("Whiplash Wordsmith"),
                    THEM.life(16),
                ]),
        ];
}
