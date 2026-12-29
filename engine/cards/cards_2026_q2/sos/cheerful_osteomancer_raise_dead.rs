// Generated from the card store by `just card header`: notes go below the end marker.
//! Cheerful Osteomancer {3}{B}
//! Creature — Orc Warlock, 4/2
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Raise Dead {B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CheerfulOsteomancerRaiseDead,
    PrintedShape::CheerfulOsteomancer,
    &[
        Printed::CheerfulOsteomancer
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::RaiseDead.abilities(&[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ])))
            .effect(&return_to_hand(target()))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::CheerfulOsteomancerRaiseDead;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Raise Dead returns a creature card to hand")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Swamp; 5])
        .graveyard(P0, &[Prop::Vanilla])
        .actions(&[
            ME.casts("Cheerful Osteomancer"),
            Resolve,
            ME.casts_face("Raise Dead", FaceIx::BACK),
            Resolve,
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            ME.has(Zone::Graveyard, Prop::Vanilla, 0),
        ])];
}
