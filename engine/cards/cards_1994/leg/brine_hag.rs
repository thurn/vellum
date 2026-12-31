// Generated from the card store by `just card header`: notes go below the end marker.
//! Brine Hag {2}{U}{U}
//! Creature — Hag, 2/2
//!
//! When this creature dies, the base power and toughness of each creature that dealt damage to it
//! this turn become 0/2. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrineHag
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&modify(
        permanents(Filter::All(&[
            creature(),
            Filter::DealtDamageToThisThisTurn,
        ])),
        &[Modification::SetBasePt(
            &Amount::Fixed(0),
            &Amount::Fixed(2),
        )],
        Duration::Indefinite,
    ))])
    .card();
