// Generated from the card store by `just card header`: notes go below the end marker.
//! Sozin's Comet {3}{R}{R}
//! Sorcery
//!
//! Each creature you control gains firebending 5 until end of turn. (Whenever it attacks, add
//! {R}{R}{R}{R}{R}. This mana lasts until end of combat.)
//! Foretell {2}{R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SozinsComet
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{2}{R}"))])
    .grants(&[firebending(5)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
