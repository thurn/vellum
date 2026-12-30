// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Cannons {2}{R}
//! Enchantment
//!
//! Whenever you cast a multicolored spell, this enchantment deals X damage to any target, where X
//! is the number of colors that spell is.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaCannons
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(),
                amount: Amount::ColorsOf(Objects::TriggeredOn),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
