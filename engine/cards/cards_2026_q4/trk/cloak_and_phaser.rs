// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloak and Phaser {8}{U}
//! Sorcery
//!
//! Strange new worlds — This spell costs {X} less to cast, where X is the number of differently
//! named lands you control.
//! Create two 2/2 black Romulan creature tokens. Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (unread 0d892299e068, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cloak and Phaser
static ROMULAN: CardDef = Token::RomulanToken.card();

pub static CARD: CardDef = Printed::CloakAndPhaser
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            )),
        ))
        .on_the_stack()
        .where_x(),
        Ability::spell()
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::Then])
            .effect(&sequence(&[
                create_tokens(you(), &ROMULAN, 2),
                draw(you(), 2),
                discard(you(), 1),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card()
    .creating(&[&ROMULAN]);
