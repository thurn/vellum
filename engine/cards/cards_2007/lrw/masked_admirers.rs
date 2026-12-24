// Generated from the card store by `just card header`: notes go below the end marker.
//! Masked Admirers {2}{G}{G}
//! Creature — Elf Shaman, 3/2
//!
//! When this creature enters, draw a card.
//! Whenever you cast a creature spell, you may pay {G}{G}. If you do, return this card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 2fa9443bb343, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskedAdmirers
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .in_graveyard()
        .effect(&sequence(&[
            may_pay(you(), mana("{G}{G}")),
            if_then(if_you_do(), &return_to_hand(this())),
        ])),
    ])
    .card();
