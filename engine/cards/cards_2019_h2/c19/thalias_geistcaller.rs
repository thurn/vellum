// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalia's Geistcaller {2}{W}
//! Creature — Human Cleric, 3/1
//!
//! Lifelink
//! Whenever you cast a spell from your graveyard, create a 1/1 white Spirit creature token with
//! flying.
//! Sacrifice a Spirit: This creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thalia's Geistcaller
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::ThaliasGeistcaller
        .keywords(Keywords::LIFELINK)
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::casts_from(Players::You, Filter::Owned(&Players::You), Zone::Graveyard)
                },
            )
            .effect(&create_tokens(you(), &SPIRIT, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
                Subtype::Spirit,
            ))]))
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        ])
        .card()
        .creating(&[&SPIRIT]);
