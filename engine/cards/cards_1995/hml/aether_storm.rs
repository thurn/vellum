// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Storm {3}{U}
//! Enchantment
//!
//! Creature spells can't be cast.
//! Pay 4 life: Destroy this enchantment. It can't be regenerated. Any player may activate this
//! ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherStorm
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(4)]))
            .effect(&destroy_without_regeneration(this()))
            .any_player(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
