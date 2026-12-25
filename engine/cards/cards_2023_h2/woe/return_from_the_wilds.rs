// Generated from the card store by `just card header`: notes go below the end marker.
//! Return from the Wilds {2}{G}
//! Sorcery
//!
//! Choose two —
//! • Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! • Create a 1/1 white Human creature token.
//! • Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::ReturnFromTheWilds
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::OntoBattlefieldTapped,
                ),
                &[],
            ),
            Mode::new(&create_tokens(you(), &HUMAN, 1), &[]),
            Mode::new(&create_tokens(you(), &FOOD, 1), &[]),
        ],
    ))])
    .card()
    .creating(&[&HUMAN, &FOOD]);
