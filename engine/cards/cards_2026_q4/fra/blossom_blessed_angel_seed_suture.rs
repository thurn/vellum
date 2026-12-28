// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossom-Blessed Angel {3}{W}
//! Creature — Angel Cleric, 2/4
//!
//! Flying, vigilance
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Seed Suture {G/W}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature. You gain 1 life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BlossomBlessedAngelSeedSuture,
    PrintedShape::BlossomBlessedAngel,
    &[
        Printed::BlossomBlessedAngel
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::SeedSuture.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                gain_life(you(), 1),
            ]),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::BlossomBlessedAngelSeedSuture;
    const ANGEL: &str = "Blossom-Blessed Angel";
    const SUTURE: &str = "Seed Suture";
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Blossom-Blessed Angel casts Seed Suture on itself, once")
        .hand(P0, &[SELF])
        .battlefield(P0, &[PLAINS; 5])
        .actions(&[
            ME.casts(ANGEL),
            Resolve,
            ME.has(Zone::Exile, SUTURE, 1),
            ME.casts_face(SUTURE, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Exile, SUTURE, 0),
            ME.pt(ANGEL, 3, 5),
            ME.life(21),
        ])];
}
