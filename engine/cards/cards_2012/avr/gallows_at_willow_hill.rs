// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallows at Willow Hill {3}
//! Artifact
//!
//! {3}, {T}, Tap three untapped Humans you control: Destroy target creature. Its controller creates
//! a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread da9418db3715, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gallows at Willow Hill
use vellum_card::cost::{Chosen, Measure};
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GallowsAtWillowHill
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Human),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(3),
                },
            ),
        ],
    ))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        destroy(target()),
        create_tokens(controller_of(nth_target(0)), &SPIRIT, 1),
    ]))])
    .card()
    .creating(&[&SPIRIT]);
