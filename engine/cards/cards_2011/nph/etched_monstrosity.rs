// Generated from the card store by `just card header`: notes go below the end marker.
//! Etched Monstrosity {5}
//! Artifact Creature — Phyrexian Golem, 10/10
//!
//! This creature enters with five -1/-1 counters on it.
//! {W}{U}{B}{R}{G}, Remove five -1/-1 counters from this creature: Target player draws three cards.
// End of the generated card header.
// Provisional (unread 4ad260cf11fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtchedMonstrosity
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(5),
        )),
        Ability::activated(Cost::of(
            mana("{W}{U}{B}{R}{G}"),
            &[CostPart::remove_n(CounterKind::MinusOne, 5)],
        ))
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 3)),
    ])
    .card();
