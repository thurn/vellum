// Generated from the card store by `just card header`: notes go below the end marker.
//! Lullmage Mentor {1}{U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Whenever a spell or ability you control counters a spell, you may create a 1/1 blue Merfolk
//! creature token.
//! Tap seven untapped Merfolk you control: Counter target spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef = Printed::LullmageMentor
    .abilities(&[
        Ability::triggered(&Trigger::counters_a_spell(Players::You))
            .effect(&may(you(), &create_tokens(you(), &MERFOLK, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(7),
            },
        )]))
        .target(&TargetSpec::spell())
        .effect(&counter(target())),
    ])
    .card()
    .creating(&[&MERFOLK]);
