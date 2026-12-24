// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Hatchery {X}{X}
//! Artifact
//!
//! This artifact enters with X charge counters on it.
//! {5}, {T}: Create a 1/1 green Snake creature token for each charge counter on this artifact.
// End of the generated card header.
// Provisional (unread 9af727356c60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Orochi Hatchery
static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = Printed::OrochiHatchery
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::X,
        )),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(
            &create_tokens_arriving(
                you(),
                &SNAKE,
                Amount::Counters(Objects::This, CounterKind::Charge),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&SNAKE]);
