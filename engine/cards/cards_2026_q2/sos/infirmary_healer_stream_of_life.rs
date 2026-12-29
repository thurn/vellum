// Generated from the card store by `just card header`: notes go below the end marker.
//! Infirmary Healer {1}{G}
//! Creature — Cat Cleric, 2/3
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Stream of Life {X}{G}
//! Sorcery
//!
//! Target player gains X life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InfirmaryHealerStreamOfLife,
    PrintedShape::InfirmaryHealer,
    &[
        Printed::InfirmaryHealer.abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::StreamOfLife.abilities(&[Ability::spell().target(&TargetSpec::player()).effect(
            &Effect::GainLife {
                player: target_player(),
                amount: Amount::X,
            },
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::InfirmaryHealerStreamOfLife;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Stream of Life gains X life")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Forest; 6])
        .actions(&[
            ME.casts("Infirmary Healer"),
            Resolve,
            ME.casts_face("Stream of Life", FaceIx::BACK),
            ME.x(3),
            ME.targets_player(ME),
            Resolve,
            ME.life(23),
        ])];
}
