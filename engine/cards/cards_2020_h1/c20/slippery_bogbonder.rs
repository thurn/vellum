// Generated from the card store by `just card header`: notes go below the end marker.
//! Slippery Bogbonder {3}{G}
//! Creature — Human Druid, 3/3
//!
//! Flash
//! Hexproof
//! When this creature enters, put a hexproof counter on target creature. Then move any number of
//! counters from among creatures you control onto that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlipperyBogbonder
    .keywords(Keywords::FLASH.union(Keywords::HEXPROOF))
    .abilities(&[when_enters(&sequence(&[
        add_counters(target(), CounterKind::Hexproof, 1),
        move_any_number_of_chosen_counters(permanents(creature_you_control()), target()),
    ]))
    .target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
