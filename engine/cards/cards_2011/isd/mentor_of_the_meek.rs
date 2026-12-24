// Generated from the card store by `just card header`: notes go below the end marker.
//! Mentor of the Meek {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever another creature you control with power 2 or less enters, you may pay {1}. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (unread 1e9064ac5068, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::MentorOfTheMeek
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
