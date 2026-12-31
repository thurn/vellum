// Generated from the card store by `just card header`: notes go below the end marker.
//! Clergy of the Holy Nimbus {W}
//! Creature — Human Cleric, 1/1
//!
//! If this creature would be destroyed, regenerate it.
//! {1}: This creature can't be regenerated this turn. Only your opponents may activate this
//! ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClergyOfTheHolyNimbus
    .abilities(&[
        Ability::replacing(&Replacement::regenerates_if_destroyed()),
        Ability::activated(Cost::mana(mana("{1}")))
            .effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::Regenerate(this()),
                    when: When::Never,
                },
                duration: Duration::EndOfTurn,
            })
            .opponents_only(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
