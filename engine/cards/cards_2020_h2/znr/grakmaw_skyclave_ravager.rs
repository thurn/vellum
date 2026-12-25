// Generated from the card store by `just card header`: notes go below the end marker.
//! Grakmaw, Skyclave Ravager {1}{B}{G}
//! Legendary Creature — Hydra Horror, 0/0
//!
//! Grakmaw enters with three +1/+1 counters on it.
//! Whenever another creature you control dies, if it had a +1/+1 counter on it, put a +1/+1 counter
//! on Grakmaw.
//! When Grakmaw dies, create an X/X black and green Hydra creature token, where X is the number of
//! +1/+1 counters on Grakmaw.
// End of the generated card header.
// Provisional (unread 36679fc956ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grakmaw, Skyclave Ravager
use vellum_card::SizedTokens;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
static HYDRA: CardDef = Token::HydraToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_HYDRA: SizedTokens = SizedTokens {
    player: you(),
    token: &HYDRA,
    count: Amount::Fixed(1),
    size: Amount::Counters(Objects::This, CounterKind::PlusOne),
};

pub static CARD: CardDef = Printed::GrakmawSkyclaveRavager
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&TRIGGER_0)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                with_counter(CounterKind::PlusOne),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&Effect::CreateSizedTokens(&SIZED_HYDRA)),
    ])
    .card()
    .creating(&[&HYDRA]);
