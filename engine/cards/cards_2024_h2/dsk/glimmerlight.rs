// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmerlight {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 white Glimmer enchantment creature token.
//! Equipped creature gets +1/+1.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Glimmerlight
static GLIMMER: CardDef = Token::GlimmerToken.card();

pub static CARD: CardDef = Printed::Glimmerlight
    .abilities(&[
        when_enters(&create_tokens(you(), &GLIMMER, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card()
    .creating(&[&GLIMMER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
