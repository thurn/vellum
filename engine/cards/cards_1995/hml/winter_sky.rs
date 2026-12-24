// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Sky {R}
//! Sorcery
//!
//! Flip a coin. If you win the flip, Winter Sky deals 1 damage to each creature and each player. If
//! you lose the flip, each player draws a card.
// End of the generated card header.
// Provisional (unread ee7f783365a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterSky
    .abilities(&[Ability::spell().effect(&sequence(&[
        flip_coin(you()),
        if_then(
            if_you_win_the_flip(),
            &Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(1),
            },
        ),
        if_then(if_you_lose_the_flip(), &draw(each_player(), 1)),
    ]))])
    .card();
