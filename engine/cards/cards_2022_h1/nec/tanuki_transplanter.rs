// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanuki Transplanter {3}{G}
//! Artifact Creature — Equipment Dog, 2/4
//!
//! Whenever this creature or equipped creature attacks, add an amount of {G} equal to its power.
//! Until end of turn, you don't lose this mana as steps and phases end.
//! Reconfigure {3} ({3}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TanukiTransplanter
    .abilities(&[
        Ability::reconfigure_attach(mana("{3}")),
        Ability::reconfigure_unattach(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
