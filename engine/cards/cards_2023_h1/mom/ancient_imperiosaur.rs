// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Imperiosaur {5}{G}{G}
//! Creature — Dinosaur, 6/6
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Trample, ward {2}
//! This creature enters with two +1/+1 counters on it for each creature that convoked it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientImperiosaur
    .keywords(Keywords::CONVOKE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(2, &Amount::Count(&Objects::Convoked)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
