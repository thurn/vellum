// Generated from the card store by `just card header`: notes go below the end marker.
//! Miara, Thorn of the Glade {1}{B}
//! Legendary Creature — Elf Scout, 1/2
//!
//! Whenever Miara or another Elf you control dies, you may pay {1} and 1 life. If you do, draw a
//! card.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "Miara or another Elf you control dies".
const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Elf), yours()])),
);

pub static CARD: CardDef = Printed::MiaraThornOfTheGlade
    .abilities(&[
        Ability::triggered(&DIES).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(mana("{1}"), &[CostPart::Life(1)])),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
