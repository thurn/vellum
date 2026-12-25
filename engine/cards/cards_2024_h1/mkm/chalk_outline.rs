// Generated from the card store by `just card header`: notes go below the end marker.
//! Chalk Outline {3}{G}
//! Enchantment
//!
//! Whenever one or more creature cards leave your graveyard, create a 2/2 white and blue Detective
//! creature token, then investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice
//! this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chalk Outline
use crate::tokens::investigate;
static DETECTIVE: CardDef = Token::DetectiveToken.card();

pub static CARD: CardDef =
    Printed::ChalkOutline
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&sequence(&[
                create_tokens(you(), &DETECTIVE, 1),
                investigate(),
            ])),
        ])
        .wordings(&[Wording::of(0).joined(&[Join::Then])])
        .card()
        .creating(&[&DETECTIVE, &crate::tokens::CLUE]);
