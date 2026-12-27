// Generated from the card store by `just card header`: notes go below the end marker.
//! Murmuring Bosk
//! Land — Forest
//!
//! ({T}: Add {G}.)
//! As this land enters, you may reveal a Treefolk card from your hand. If you don't, this land
//! enters tapped.
//! {T}: Add {W} or {B}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurmuringBosk
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&Filter::Subtype(
            Subtype::Treefolk,
        ))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_0101,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
