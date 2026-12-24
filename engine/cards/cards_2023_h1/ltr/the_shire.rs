// Generated from the card store by `just card header`: notes go below the end marker.
//! The Shire
//! Legendary Land
//!
//! The Shire enters tapped unless you control a legendary creature.
//! {T}: Add {G}.
//! {1}{G}, {T}, Tap an untapped creature you control: Create a Food token.
// End of the generated card header.
// Provisional (unread 0c8b33f1f982, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::TheShire
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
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
                        measure: Measure::Count(1),
                    },
                ),
            ],
        ))
        .effect(&create_tokens(you(), &FOOD, 1)),
    ])
    .card()
    .creating(&[&FOOD]);
