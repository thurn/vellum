// Generated from the card store by `just card header`: notes go below the end marker.
//! Jetmir's Fixer {R}{G}
//! Creature — Cat Warrior, 2/2
//!
//! {R}{G}: This creature gets +1/+1 until end of turn. If mana from a Treasure was spent to
//! activate this ability, put a +1/+1 counter on this creature instead.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JetmirsFixer
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{G}"), &[])).effect(&if_else(
            Condition::ActivationSpentFrom(Subtype::Treasure),
            &add_counters(this(), CounterKind::PlusOne, 1),
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
