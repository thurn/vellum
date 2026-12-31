// Generated from the card store by `just card header`: notes go below the end marker.
//! Ifh-Bíff Efreet {2}{G}{G}
//! Creature — Efreet, 3/3
//!
//! Flying
//! {G}: This creature deals 1 damage to each creature with flying and each player. Any player may
//! activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IfhBiffEfreet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ])),
            ),
            amount: Amount::Fixed(1),
        })
        .any_player()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
