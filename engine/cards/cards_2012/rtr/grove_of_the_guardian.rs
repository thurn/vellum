// Generated from the card store by `just card header`: notes go below the end marker.
//! Grove of the Guardian
//! Land
//!
//! {T}: Add {C}.
//! {3}{G}{W}, {T}, Tap two untapped creatures you control, Sacrifice this land: Create an 8/8 green
//! and white Elemental creature token with vigilance.
// End of the generated card header.
// Provisional (unread 1ab46ad70476, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grove of the Guardian
use vellum_card::cost::{Chosen, Measure};
static ELEMENTAL: CardDef = Token::ElementalToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::GroveOfTheGuardian
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}{G}{W}"),
            &[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        other: false,
                        measure: Measure::Count(2),
                    },
                ),
                CostPart::SACRIFICE,
            ],
        ))
        .effect(&create_tokens(you(), &ELEMENTAL, 1)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
