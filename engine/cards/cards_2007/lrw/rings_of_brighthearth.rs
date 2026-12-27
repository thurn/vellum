// Generated from the card store by `just card header`: notes go below the end marker.
//! Rings of Brighthearth {3}
//! Artifact
//!
//! Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you do, copy
//! that ability. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingsOfBrighthearth
    .abilities(&[
        Ability::triggered(&Trigger::activates(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])])
    .card();
