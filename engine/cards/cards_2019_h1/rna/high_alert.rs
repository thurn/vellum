// Generated from the card store by `just card header`: notes go below the end marker.
//! High Alert {1}{W}{U}
//! Enchantment
//!
//! Each creature you control assigns combat damage equal to its toughness rather than its power.
//! Creatures you control can attack as though they didn't have defender.
//! {2}{W}{U}: Untap target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighAlert
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            },
            Assigns::Toughness,
        )),
        Ability::rule_change(&attack_despite_defender(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        })),
        Ability::activated(Cost::mana(mana("{2}{W}{U}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
