// Generated from the card store by `just card header`: notes go below the end marker.
//! Freyalise's Charm {G}{G}
//! Enchantment
//!
//! Whenever an opponent casts a black spell, you may pay {G}{G}. If you do, you draw a card.
//! {G}{G}: Return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread 82d694cb2262, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreyalisesCharm
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Colors(Colors::BLACK),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{G}{G}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::activated(Cost::mana(mana("{G}{G}"))).effect(&return_to_hand(this())),
    ])
    .wordings(&[
        Wording::of(0).says_you_at(&[1]).joined(&[Join::Stop]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
