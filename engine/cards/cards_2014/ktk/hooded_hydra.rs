// Generated from the card store by `just card header`: notes go below the end marker.
//! Hooded Hydra {X}{G}{G}
//! Creature — Snake Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! When this creature dies, create a 1/1 green Snake creature token for each +1/+1 counter on it.
//! Morph {3}{G}{G}
//! As this creature is turned face up, put five +1/+1 counters on it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SNAKE: CardDef = Token::SnakeTokenG.card();

pub static CARD: CardDef = Printed::HoodedHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &SNAKE,
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Arrival::NONE,
        )),
        Ability::replacing(&Replacement::turned_face_up_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{G}{G}")))])
    .card()
    .creating(&[&SNAKE]);
