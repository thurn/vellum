// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastly Demise {B}
//! Instant
//!
//! Destroy target nonblack creature if its toughness is less than or equal to the number of cards
//! in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastlyDemise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&if_then(
            Condition::Compare(
                Amount::Toughness(target()),
                Comparison::AtMost,
                Amount::Count(&cards_in(Zone::Graveyard, &you(), Filter::Any)),
            ),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
