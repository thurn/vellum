// Generated from the card store by `just card header`: notes go below the end marker.
//! Etched Oracle {4}
//! Artifact Creature — Wizard, 0/0
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
//! {1}, Remove four +1/+1 counters from this creature: Target player draws three cards.
// End of the generated card header.
// Provisional (unread 5aa366baf40b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtchedOracle
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_n(CounterKind::PlusOne, 4)],
        ))
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 3)),
    ])
    .card();
