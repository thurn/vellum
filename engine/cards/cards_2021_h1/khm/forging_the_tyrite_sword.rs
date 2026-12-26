// Generated from the card store by `just card header`: notes go below the end marker.
//! Forging the Tyrite Sword {1}{R}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Create a Treasure token.
//! III — Search your library for a card named Halvar, God of Battle or an Equipment card, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ForgingTheTyriteSword
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::chapter(3).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Named("Halvar, God of Battle"),
                Filter::Subtype(Subtype::Equipment),
            ]),
            Found::RevealToHand,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);
