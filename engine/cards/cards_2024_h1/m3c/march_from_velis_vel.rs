// Generated from the card store by `just card header`: notes go below the end marker.
//! March from Velis Vel {2}{U}
//! Sorcery
//!
//! Choose a nonbasic land type. Each land you control of that type becomes a copy of target
//! creature you control until end of turn and gains haste until end of turn.
//! Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchFromVelisVel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))
        .effect(&Effect::Choice(ChoiceEffect::CopyLandsOfChosenType {
            model: target(),
        }))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{U}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
