// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwhip Sliver {2}{B}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "{2}, Sacrifice this permanent: Target player discards a card at random.
//! Activate only as a sorcery."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindwhipSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard_at_random(target_player(), Amount::Fixed(1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
