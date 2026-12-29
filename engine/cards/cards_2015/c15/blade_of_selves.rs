// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade of Selves {2}
//! Artifact — Equipment
//!
//! Equipped creature has myriad. (Whenever it attacks, for each opponent other than defending
//! player, you may create a token copy that's tapped and attacking that player or a planeswalker
//! they control. Exile the tokens at end of combat.)
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeOfSelves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .grants(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
