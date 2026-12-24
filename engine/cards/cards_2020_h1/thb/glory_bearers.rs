// Generated from the card store by `just card header`: notes go below the end marker.
//! Glory Bearers {3}{W}
//! Enchantment Creature — Human Cleric, 3/4
//!
//! Whenever another creature you control attacks, it gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread e49a36ab9825, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GloryBearers
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(0, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
