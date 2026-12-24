// Generated from the card store by `just card header`: notes go below the end marker.
//! Hair-Strung Koto {6}
//! Artifact
//!
//! Tap an untapped creature you control: Target player mills a card.
// End of the generated card header.
// Provisional (unread 1b79d4b67d7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::HairStrungKoto
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 1))])
    .card();
