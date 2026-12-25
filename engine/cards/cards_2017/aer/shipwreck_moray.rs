// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipwreck Moray {3}{U}
//! Creature — Fish, 0/5
//!
//! When this creature enters, you get {E}{E}{E}{E} (four energy counters).
//! Pay {E}: This creature gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 15d7ce3188e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShipwreckMoray
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 4)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            1,
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
