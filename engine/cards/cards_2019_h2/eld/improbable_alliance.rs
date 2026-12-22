// Generated from the card store by `just card header`: notes go below the end marker.
//! Improbable Alliance {U}{R}
//! Enchantment
//!
//! Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with
//! flying.
//! {4}{U}{R}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 447128d2a251: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Improbable Alliance
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::ImprobableAlliance
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &FAERIE, 1)),
            Ability::activated(Cost::mana(mana("{4}{U}{R}")))
                .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        ])
        .card()
        .creating(&[&FAERIE]);
