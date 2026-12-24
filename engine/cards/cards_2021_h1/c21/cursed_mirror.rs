// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Mirror {2}{R}
//! Artifact
//!
//! {T}: Add {R}.
//! As this artifact enters, you may have it become a copy of any creature on the battlefield until
//! end of turn, except it has haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedMirror
    .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::HASTE)])])
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::become_copy_as_enters(
            &creature(),
            Some(ExceptIx::new(0)),
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
