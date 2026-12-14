// Generated from the card store by `just card header`: notes go below the end marker.
//! Silkbind Faerie {2}{W/U}
//! Creature — Faerie Rogue, 1/3
//!
//! Flying
//! {1}{W/U}, {Q}: Tap target creature. ({Q} is the untap symbol.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilkbindFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W/U}"), &[CostPart::UNTAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
