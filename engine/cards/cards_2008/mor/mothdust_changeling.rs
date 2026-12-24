// Generated from the card store by `just card header`: notes go below the end marker.
//! Mothdust Changeling {U}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! Tap an untapped creature you control: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 91eeb4125695: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::MothdustChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
