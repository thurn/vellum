// Generated from the card store by `just card header`: notes go below the end marker.
//! Brand of Ill Omen {3}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Cumulative upkeep {R} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Enchanted creature's controller can't cast creature spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrandOfIllOmen
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{R}"))),
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::ControllerOf(Objects::AttachedTo),
                    when: When::Never,
                    what: Governed::CastSpells(creature()),
                }
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
