// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyre Rhymer {1}{R}{R}
//! Creature — Elemental Sorcerer, 3/3
//!
//! Prowess
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Molten Tide {R}
//! Instant
//!
//! Until end of turn, whenever you tap a Mountain for mana, add an additional {R}.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXTRA_RED: ManaChange = ManaChange::adds(
    Tapped::Your(Filter::Subtype(Subtype::Mountain)),
    Added::Of(ManaSet::one(ManaColor::Red)),
);

pub static CARD: CardDef = card_with_shape(
    Card::PyreRhymerMoltenTide,
    PrintedShape::PyreRhymer,
    &[
        Printed::PyreRhymer.abilities(&[
            Ability::prowess(),
            Ability::replacing(&Replacement::ENTERS_PREPARED),
        ]),
        Printed::MoltenTide
            .abilities(&[Ability::spell().effect(&change_mana(&EXTRA_RED, Duration::EndOfTurn))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::PyreRhymerMoltenTide;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Molten Tide doubles Mountain mana for the rest of the turn")
                .hand(P0, &[CARD_NAME, CARD_NAME])
                .battlefield(P0, &[Card::Mountain; 6])
                .actions(&[
                    ME.casts("Pyre Rhymer"),
                    Resolve,
                    ME.casts_face("Molten Tide", FaceIx::BACK),
                    Resolve,
                    Resolve,
                    ME.casts("Pyre Rhymer"),
                    Resolve,
                    ME.controls("Pyre Rhymer", 2),
                ]),
        ];
}
