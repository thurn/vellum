// Generated from the card store by `just card header`: notes go below the end marker.
//! Printlifter Ooze {1}{G}
//! Creature — Ooze, 2/2
//!
//! Deathtouch
//! Whenever this creature or another creature you control is turned face up, create a 0/0 green
//! Ooze creature token with trample. The token enters with X +1/+1 counters on it, where X is the
//! number of other creatures you control.
//! Disguise {3}{G}
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Printlifter Ooze
static OOZE: CardDef = Token::OozeToken.keywords(Keywords::TRAMPLE).card();

const TURNED_UP: Trigger = Trigger::of(
    TriggerEvent::TurnedFaceUp,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

/// The token isn't on the battlefield yet as X is counted, so every creature you control is
/// one of the "other creatures".
const OTHER_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::PrintlifterOoze
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&TURNED_UP).effect(&create_tokens_arriving(
            you(),
            &OOZE,
            Amount::Fixed(1),
            Arrival {
                counters: &[(CounterKind::PlusOne, OTHER_CREATURES)],
                ..Arrival::NONE
            },
        )),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{3}{G}")))])
    .card()
    .creating(&[&OOZE]);
