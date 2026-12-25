// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrostatic Pummeler {3}
//! Artifact Creature — Construct, 1/1
//!
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! Pay {E}{E}{E}: This creature gets +X/+X until end of turn, where X is its power.
// End of the generated card header.
// Provisional (unread 80bd30f45e80, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectrostaticPummeler
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            3,
        )]))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Power(Objects::This),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
