// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Panther, Claws of Bast {2}{W}
//! Legendary Creature — Human Warrior Hero, 3/3
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Whenever a creature you control attacks alone, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 85c13c456e79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::BlackPantherClawsOfBast
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        that_card(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
