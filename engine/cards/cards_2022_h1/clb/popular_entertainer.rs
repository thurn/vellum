// Generated from the card store by `just card header`: notes go below the end marker.
//! Popular Entertainer {1}{R}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever one or more creatures you control deal combat damage
//! to a player, goad target creature that player controls." (Until your next turn, that creature
//! attacks each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HITS: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::PopularEntertainer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&HITS)
        .target(&TargetSpec::creature().that_player_controls())
        .effect(&goad(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
