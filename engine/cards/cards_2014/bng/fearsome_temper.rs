// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearsome Temper {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has "{2}{R}: Target creature can't block this creature this
//! turn."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearsomeTemper
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
