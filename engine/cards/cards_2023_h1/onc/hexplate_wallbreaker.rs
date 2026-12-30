// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexplate Wallbreaker {3}{R}{R}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+2.
//! Whenever equipped creature attacks, if it's the first combat phase of the turn, untap each
//! attacking creature. After this phase, there is an additional combat phase.
//! Equip {3}{R}
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexplateWallbreaker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip(mana("{3}{R}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
