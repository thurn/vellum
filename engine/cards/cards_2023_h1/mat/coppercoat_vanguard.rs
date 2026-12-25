// Generated from the card store by `just card header`: notes go below the end marker.
//! Coppercoat Vanguard {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Each other Human you control gets +1/+0 and has ward {1}. (Whenever it becomes the target of a
//! spell or ability an opponent controls, counter it unless that player pays {1}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoppercoatVanguard
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Human),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0), Modification::grant(0)],
    })])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
