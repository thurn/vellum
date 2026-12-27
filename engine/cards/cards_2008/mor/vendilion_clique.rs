// Generated from the card store by `just card header`: notes go below the end marker.
//! Vendilion Clique {1}{U}{U}
//! Legendary Creature — Faerie Wizard, 3/1
//!
//! Flash
//! Flying
//! When Vendilion Clique enters, look at target player's hand. You may choose a nonland card from
//! it. If you do, that player reveals the chosen card, puts it on the bottom of their library, then
//! draws a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VendilionClique
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&sequence(&[
        look_at(you(), hand_of(&target_player())),
        may_choose(
            you(),
            cards_in(Zone::Hand, &target_player(), nonland()),
            Prompt::new(Purpose::PutOnBottom).most(1),
        ),
        if_then(
            if_you_do(),
            &sequence(&[
                reveal(those()),
                put_into_library(those(), LibraryPosition::Bottom),
                draw(target_player(), 1),
            ]),
        ),
    ]))
    .target(&TargetSpec::player())])
    .card();
