// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Ironworks {2}{R}
//! Artifact
//!
//! Whenever you attack, you get {E} (an energy counter).
//! {T}, Pay {E}{E}{E}: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Phyrexian Ironworks
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::PhyrexianIronworks
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&add_player_counters(
            you(),
            CounterKind::Energy,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 3),
        ]))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
