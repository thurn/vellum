// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherworks Marvel {4}
//! Legendary Artifact
//!
//! Whenever a permanent you control is put into a graveyard, you get {E} (an energy counter).
//! {T}, Pay six {E}: Look at the top six cards of your library. You may cast a spell from among
//! them without paying its mana cost. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// A permanent put into a graveyard was on the battlefield, so its last moment there says who
/// controlled it. The Marvel is one of the permanents its controller controls.
const PERMANENT_LOST: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    Subject::A(Filter::Whose(&Players::You)),
);

pub static CARD: CardDef = Printed::AetherworksMarvel
    .abilities(&[
        Ability::triggered(&PERMANENT_LOST).effect(&add_player_counters(
            you(),
            CounterKind::Energy,
            1,
        )),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 6)],
        ))
        .effect(&dig_looking(
            you(),
            Amount::Fixed(6),
            Taken::MayCastFree,
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();
