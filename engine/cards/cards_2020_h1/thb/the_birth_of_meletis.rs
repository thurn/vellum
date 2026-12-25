// Generated from the card store by `just card header`: notes go below the end marker.
//! The Birth of Meletis {1}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
//! II — Create a 0/4 colorless Wall artifact creature token with defender.
//! III — You gain 2 life.
// End of the generated card header.
// Provisional (unread 39309c63f374, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Birth of Meletis
static WALL: CardDef = Token::WallToken.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::TheBirthOfMeletis
    .abilities(&[
        Ability::chapter(1).effect(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::chapter(2).effect(&create_tokens(you(), &WALL, 1)),
        Ability::chapter(3).effect(&gain_life(you(), 2)),
    ])
    .card()
    .creating(&[&WALL]);
