// Generated from the card store by `just card header`: notes go below the end marker.
//! Ribtruss Roaster {4}{G}
//! Creature — Troll Druid, 3/3
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. This creature
//! enters with that many +1/+1 counters on it.)
//! At the beginning of your end step, create a number of 1/1 black and green Pest creature tokens
//! equal to the number of +1/+1 counters on this creature. They have "When this token dies, you
//! gain 1 life."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ribtruss Roaster
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::RibtrussRoaster
    .abilities(&[
        Ability::devour(1),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &PEST,
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Arrival::NONE,
            ),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&PEST]);
