// Generated from the card store by `just card header`: notes go below the end marker.
//! Audience with Trostani {2}{G}
//! Sorcery
//!
//! Create a 0/1 green Plant creature token, then draw cards equal to the number of differently
//! named creature tokens you control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Audience with Trostani
static PLANT: CardDef = Token::PlantToken.card();

pub static CARD: CardDef = Printed::AudienceWithTrostani
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            create_tokens(you(), &PLANT, 1),
            Effect::Draw {
                player: you(),
                count: Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Token,
                    ])),
                ),
            },
        ]))])
    .card()
    .creating(&[&PLANT]);
