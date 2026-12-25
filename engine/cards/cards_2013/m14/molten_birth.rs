// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Birth {1}{R}{R}
//! Sorcery
//!
//! Create two 1/1 red Elemental creature tokens, then flip a coin. If you win the flip, return
//! Molten Birth to its owner's hand.
// End of the generated card header.
// Provisional (unread 833d5a457128, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Molten Birth
static ELEMENTAL: CardDef = Token::ElementalTokenR.card();

pub static CARD: CardDef = Printed::MoltenBirth
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &ELEMENTAL, 2),
        sequence(&[
            flip_coin(you()),
            if_then(if_you_win_the_flip(), &return_to_hand(this())),
        ]),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&ELEMENTAL]);
