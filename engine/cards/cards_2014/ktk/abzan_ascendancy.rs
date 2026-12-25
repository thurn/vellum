// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Ascendancy {W}{B}{G}
//! Enchantment
//!
//! When this enchantment enters, put a +1/+1 counter on each creature you control.
//! Whenever a nontoken creature you control dies, create a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 1008f019240d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Abzan Ascendancy
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AbzanAscendancy
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
