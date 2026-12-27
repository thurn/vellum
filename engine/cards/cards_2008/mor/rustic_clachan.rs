// Generated from the card store by `just card header`: notes go below the end marker.
//! Rustic Clachan
//! Land
//!
//! As this land enters, you may reveal a Kithkin card from your hand. If you don't, this land
//! enters tapped.
//! {T}: Add {W}.
//! Reinforce 1—{1}{W} ({1}{W}, Discard this card: Put a +1/+1 counter on target creature.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RusticClachan
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&Filter::Subtype(
            Subtype::Kithkin,
        ))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::reinforce(1, mana("{1}{W}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
