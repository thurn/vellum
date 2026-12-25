// Generated from the card store by `just card header`: notes go below the end marker.
//! In the Web of War {3}{R}{R}
//! Enchantment
//!
//! Whenever a creature you control enters, it gets +2/+0 and gains haste until end of turn.
// End of the generated card header.
// Provisional (unread fb65475d7ad1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::InTheWebOfWar
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::HASTE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
