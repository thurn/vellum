// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathless Ancient {4}{B}{B}
//! Creature — Vampire Knight, 4/4
//!
//! Flying
//! Tap three untapped Vampires you control: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread b785c02d97f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DeathlessAncient
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .in_graveyard()
    .effect(&return_to_hand(this()))])
    .card();
