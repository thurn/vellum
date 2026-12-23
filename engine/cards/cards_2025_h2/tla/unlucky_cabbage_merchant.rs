// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlucky Cabbage Merchant {1}{G}
//! Creature — Human Citizen, 2/2
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Whenever you sacrifice a Food, you may search your library for a basic land card and put it onto
//! the battlefield tapped. If you search your library this way, put this creature on the bottom of
//! its owner's library, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::UnluckyCabbageMerchant
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    you(),
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Food)),
                )
            },
        )
        .effect(&sequence(&[
            may(
                you(),
                &search(
                    you(),
                    Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
                    Found::OntoBattlefieldTappedWithoutShuffle,
                ),
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::PutIntoLibrary {
                        objects: this(),
                        position: LibraryPosition::Bottom,
                    },
                    Effect::Shuffle { player: you() },
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&FOOD]);
