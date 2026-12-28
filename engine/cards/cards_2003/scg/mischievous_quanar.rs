// Generated from the card store by `just card header`: notes go below the end marker.
//! Mischievous Quanar {4}{U}
//! Creature — Beast, 3/3
//!
//! {3}{U}{U}: Turn this creature face down.
//! Morph {1}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, copy target instant or sorcery spell. You may choose new
//! targets for that copy.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MischievousQuanar
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&turn_face_down(this())),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
            .effect(&copy_spell(target())),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{U}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
