// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Swarmlord {4}{G}{G}
//! Creature — Phyrexian Insect Horror, 4/4
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! At the beginning of your upkeep, create a 1/1 green Phyrexian Insect creature token with infect
//! for each poison counter your opponents have.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Phyrexian Swarmlord
static PHYREXIAN_INSECT: CardDef = Token::PhyrexianInsectToken
    .keywords(Keywords::INFECT)
    .card();

pub static CARD: CardDef = Printed::PhyrexianSwarmlord
    .keywords(Keywords::INFECT)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &PHYREXIAN_INSECT,
                Amount::PlayerCounters(Players::EachOpponent, CounterKind::Poison),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&PHYREXIAN_INSECT]);
