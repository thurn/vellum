// Generated from the card store by `just card header`: notes go below the end marker.
//! Meletis Charlatan {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! {2}{U}, {T}: The controller of target instant or sorcery spell copies it. That player may choose
//! new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeletisCharlatan
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
            .effect(&copy_spell_for(its_controller(), target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
