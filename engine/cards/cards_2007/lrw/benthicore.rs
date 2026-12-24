// Generated from the card store by `just card header`: notes go below the end marker.
//! Benthicore {6}{U}
//! Creature — Elemental, 5/5
//!
//! When this creature enters, create two 1/1 blue Merfolk Wizard creature tokens.
//! Tap two untapped Merfolk you control: Untap this creature. It gains shroud until end of turn.
//! (It can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread f6624c5f427f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Benthicore
use vellum_card::cost::{Chosen, Measure};
static MERFOLK_WIZARD: CardDef = Token::MerfolkWizardToken.card();

pub static CARD: CardDef = Printed::Benthicore
    .abilities(&[
        when_enters(&create_tokens(you(), &MERFOLK_WIZARD, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )]))
        .effect(&sequence(&[
            Effect::Untap(this()),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::SHROUD)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card()
    .creating(&[&MERFOLK_WIZARD]);
