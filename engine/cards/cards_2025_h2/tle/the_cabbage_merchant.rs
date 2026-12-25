// Generated from the card store by `just card header`: notes go below the end marker.
//! The Cabbage Merchant {2}{G}
//! Legendary Creature — Human Citizen, 2/2
//!
//! Whenever an opponent casts a noncreature spell, create a Food token. (It's an artifact with
//! "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Whenever a creature deals combat damage to you, sacrifice a Food token.
//! Tap two untapped Foods you control: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 1e65ce402846, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::Subject;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::TheCabbageMerchant
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature()))
            .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Types(Types::CREATURE)),
            Players::You,
            true,
        ))
        .effect(&sacrifice_chosen(
            you(),
            Filter::All(&[Filter::Subtype(Subtype::Food), Filter::Token]),
            1,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Food),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(2),
                },
            )]),
            ManaSet::any_color(1),
        ),
    ])
    .card()
    .creating(&[&FOOD]);
