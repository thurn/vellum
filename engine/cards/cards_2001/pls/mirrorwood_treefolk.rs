// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorwood Treefolk {3}{G}
//! Creature — Treefolk, 2/4
//!
//! {2}{R}{W}: The next time damage would be dealt to this creature this turn, that damage is dealt
//! to any target instead.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorwoodTreefolk
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}{W}")))
        .target(&TargetSpec::any_target())
        .effect(&redirect_next_event_to_this())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
