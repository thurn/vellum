// Generated from the card store by `just card header`: notes go below the end marker.
//! Pigment Wrangler {4}{R}
//! Creature — Orc Sorcerer, 4/4
//!
//! Flying
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Striking Palette {R}
//! Sorcery
//!
//! When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PigmentWranglerStrikingPalette,
    PrintedShape::PigmentWrangler,
    &[
        Printed::PigmentWrangler
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::StrikingPalette
            .abilities(&[
                Ability::spell().effect(&delay(1)),
                Ability::triggered(
                    &Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn(),
                )
                .effect(&copy_spell(Objects::TriggeredOn)),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::Stop]).says_that_spell()]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::PigmentWranglerStrikingPalette;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Striking Palette copies only the next instant or sorcery")
        .interaction(&[Card::LightningBolt])
        .hand(P0, &[CARD_NAME, Card::LightningBolt, Card::LightningBolt])
        .battlefield(P0, &[Card::Mountain; 8])
        .actions(&[
            ME.casts("Pigment Wrangler"),
            Resolve,
            ME.casts_face("Striking Palette", FaceIx::BACK),
            Resolve,
            ME.casts(Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.casts(Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(11),
        ])];
}
