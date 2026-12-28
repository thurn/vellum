// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake Familiar {1}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! When this creature enters, sacrifice it unless you return an enchantment to its owner's hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakeFamiliar.keywords(Keywords::FLYING).card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
