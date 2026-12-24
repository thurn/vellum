// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerer's Broom {2}
//! Artifact Creature — Spirit, 2/1
//!
//! Whenever you sacrifice another permanent, you may pay {3}. If you do, create a token that's a
//! copy of this creature.
// End of the generated card header.
// Provisional (unread 3a2ffceef29c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorcerersBroom
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::Another(Filter::Any)) },
    )
    .effect(&sequence(&[
        may_pay(you(), mana("{3}")),
        if_then(if_you_do(), &create_copy(you(), this())),
    ]))])
    .card();
