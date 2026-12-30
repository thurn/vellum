// Generated from the card store by `just card header`: notes go below the end marker.
//! Lashknife Barrier {2}{W}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! If a source would deal damage to a creature you control, it deals that much damage minus 1 to
//! that creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Filter = Filter::All(&[creature(), yours()]);

/// "If a source would deal damage to a creature you control".
static TO_YOUR_CREATURES: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(permanents(YOUR_CREATURES))),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::LashknifeBarrier
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::replacing(&Replacement::deals_less(&TO_YOUR_CREATURES, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
