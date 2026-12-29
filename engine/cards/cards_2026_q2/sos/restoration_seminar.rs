// Generated from the card store by `just card header`: notes go below the end marker.
//! Restoration Seminar {5}{W}{W}
//! Sorcery — Lesson
//!
//! Return target nonland permanent card from your graveyard to the battlefield.
//! Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a
//! copy of it from exile without paying its mana cost at the beginning of each of your first main
//! phases.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestorationSeminar
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::paradigm(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEMINAR: &str = Card::RestorationSeminar;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Restoration Seminar and its copy each return a chosen nonland permanent card",
    )
    .battlefield(P0, &[Card::Plains; 7])
    .hand(P0, &[SEMINAR])
    .graveyard(
        P0,
        &[
            Card::Swamp,
            Prop::Instant,
            Prop::Vanilla,
            Prop::Flier,
            Prop::GreenCreature,
        ],
    )
    .library(P0, &[Card::Plains; 4])
    .library(P1, &[Card::Island; 4])
    .actions(&[
        ME.casts(SEMINAR),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.has(Zone::Battlefield, Prop::Vanilla, 1),
        ME.has(Zone::Graveyard, Prop::Flier, 1),
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, SEMINAR),
        ME.targets(Prop::Flier),
        Resolve,
        ME.has(Zone::Battlefield, Prop::Flier, 1),
        ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
        ME.has(Zone::Graveyard, Card::Swamp, 1),
        ME.has(Zone::Graveyard, Prop::Instant, 1),
    ])];
}
