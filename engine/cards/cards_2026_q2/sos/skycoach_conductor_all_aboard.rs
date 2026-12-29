// Generated from the card store by `just card header`: notes go below the end marker.
//! Skycoach Conductor {2}{U}
//! Creature — Bird Pilot, 2/3
//!
//! Flash
//! Flying, vigilance
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! All Aboard {U}
//! Instant
//!
//! Exile target non-Pilot creature you control, then return that card to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SkycoachConductorAllAboard,
    PrintedShape::SkycoachConductor,
    &[
        Printed::SkycoachConductor
            .keywords(
                Keywords::FLASH
                    .union(Keywords::FLYING)
                    .union(Keywords::VIGILANCE),
            )
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::AllAboard
            .abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        creature(),
                        Filter::Not(&Filter::Subtype(Subtype::Pilot)),
                        yours(),
                    ]),
                ))
                .effect(&sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]))])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::SkycoachConductorAllAboard;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("All Aboard cannot target a Pilot")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Island; 4])
        .actions(&[
            ME.casts("Skycoach Conductor"),
            Resolve,
            ME.deciding(DecisionKind::Priority, 1),
            ME.has(Zone::Exile, "All Aboard", 1),
        ])];
}
