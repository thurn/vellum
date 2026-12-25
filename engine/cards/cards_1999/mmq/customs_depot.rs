// Generated from the card store by `just card header`: notes go below the end marker.
//! Customs Depot {1}{U}
//! Enchantment
//!
//! Whenever you cast a creature spell, you may pay {1}. If you do, draw a card, then discard a
//! card.
// End of the generated card header.
// Provisional (unread e2a8168348fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CustomsDepot
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &sequence(&[draw(you(), 1), discard(you(), 1)])),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then])])
    .card();
