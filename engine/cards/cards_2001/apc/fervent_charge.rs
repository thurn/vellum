// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Charge {1}{R}{W}{B}
//! Enchantment
//!
//! Whenever a creature you control attacks, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread b5f02ca8889a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FerventCharge
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
