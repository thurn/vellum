// Generated from the card store by `just card header`: notes go below the end marker.
//! Renowned Weaver {G}
//! Creature — Human Shaman, 1/1
//!
//! {1}{G}, Sacrifice this creature: Create a 1/3 green Spider enchantment creature token with
//! reach. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (unread afcb81aa55f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Renowned Weaver
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::RenownedWeaver
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &SPIDER, 1)),
    ])
    .card()
    .creating(&[&SPIDER]);
