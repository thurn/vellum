// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon the School {3}{W}
//! Kindred Sorcery — Merfolk
//!
//! Create two 1/1 blue Merfolk Wizard creature tokens.
//! Tap four untapped Merfolk you control: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread b034ddf67b50, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Summon the School
use vellum_card::cost::{Chosen, Measure};
static MERFOLK_WIZARD: CardDef = Token::MerfolkWizardToken.card();

pub static CARD: CardDef = Printed::SummonTheSchool
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &MERFOLK_WIZARD, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(4),
            },
        )]))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card()
    .creating(&[&MERFOLK_WIZARD]);
