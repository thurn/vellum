// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakestone Gargoyle {3}{W}
//! Creature — Gargoyle, 3/4
//!
//! Defender, flying
//! {1}{W}: Creatures you control with defender can attack this turn as though they didn't have
//! defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakestoneGargoyle
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::DEFENDER),
                ]),
            }),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
