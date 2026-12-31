// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Order of Jarkeld {2}{W}{W}
//! Creature — Human Knight, 1+*/1+*
//!
//! As this creature enters, choose an opponent.
//! Lost Order of Jarkeld's power and toughness are each equal to 1 plus the number of creatures the
//! chosen player controls.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostOrderOfJarkeld
    .abilities(&[Ability::replacing(&Replacement::choose_as_enters(
        ChosenKind::Opponent,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
