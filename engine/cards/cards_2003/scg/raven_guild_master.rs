// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven Guild Master {1}{U}{U}
//! Creature — Human Wizard Mutant, 1/1
//!
//! Whenever this creature deals combat damage to a player, that player exiles the top ten cards of
//! their library.
//! Morph {2}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_PLAYER: Players = that_player();

pub static CARD: CardDef = Printed::RavenGuildMaster
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&exile(top_of_library(&THAT_PLAYER, 10))),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
