// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkeeper {6}{W}
//! Creature — Elemental, 3/3
//!
//! Vivid — When this creature enters, create X 1/1 green and white Kithkin creature tokens, where X
//! is the number of colors among permanents you control.
//! Tap three untapped creatures you control: This creature gets +3/+0 and gains flying until end of
//! turn.
// End of the generated card header.
// Provisional (unread f18033c24d41, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kithkeeper
use vellum_card::cost::{Chosen, Measure};
static KITHKIN: CardDef = Token::KithkinToken.card();

pub static CARD: CardDef = Printed::Kithkeeper
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &KITHKIN,
                Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
                Arrival::NONE,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card()
    .creating(&[&KITHKIN]);
