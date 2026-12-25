// Generated from the card store by `just card header`: notes go below the end marker.
//! Ringskipper {1}{U}
//! Creature — Faerie Wizard, 1/1
//!
//! Flying
//! When this creature dies, clash with an opponent. If you win, return this card to its owner's
//! hand. (Each clashing player reveals the top card of their library, then puts that card on their
//! choice of the top or bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (unread 71bd14386f07, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ringskipper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        clash_with_an_opponent(),
        if_then(
            if_you_win_the_clash(),
            &return_to_hand(that_card_from_your_graveyard()),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
