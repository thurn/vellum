// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifesmith {1}{G}
//! Creature — Human Artificer, 2/1
//!
//! Whenever you cast an artifact spell, you may pay {1}. If you do, you gain 3 life.
// End of the generated card header.
// Provisional (unread e2a8a120ecac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifesmith
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &gain_life(you(), 3)),
    ]))])
    .card();
