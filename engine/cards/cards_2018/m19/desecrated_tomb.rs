// Generated from the card store by `just card header`: notes go below the end marker.
//! Desecrated Tomb {3}
//! Artifact
//!
//! Whenever one or more creature cards leave your graveyard, create a 1/1 black Bat creature token
//! with flying.
// End of the generated card header.
// Provisional (unread b08655e2bb5d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Desecrated Tomb
static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::DesecratedTomb
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&create_tokens(you(), &BAT, 1)),
        ])
        .card()
        .creating(&[&BAT]);
