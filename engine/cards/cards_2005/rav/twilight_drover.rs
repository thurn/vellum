// Generated from the card store by `just card header`: notes go below the end marker.
//! Twilight Drover {2}{W}
//! Creature — Spirit, 1/1
//!
//! Whenever a creature token leaves the battlefield, put a +1/+1 counter on this creature.
//! {2}{W}, Remove a +1/+1 counter from this creature: Create two 1/1 white Spirit creature tokens
//! with flying.
// End of the generated card header.
// Provisional (unread 2521706b17bd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Twilight Drover
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::TwilightDrover
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{2}{W}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&create_tokens(you(), &SPIRIT, 2)),
    ])
    .card()
    .creating(&[&SPIRIT]);
