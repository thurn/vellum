// Generated from the card store by `just card header`: notes go below the end marker.
//! Sumala Rumblers {2}{G/W}{G/W}
//! Creature — Wurm, */4
//!
//! Sumala Rumblers's power is equal to the number of creatures you control.
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::SumalaRumblers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&YOUR_CREATURES)],
        }),
        Ability::myriad(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
