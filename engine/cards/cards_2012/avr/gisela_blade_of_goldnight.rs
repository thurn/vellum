// Generated from the card store by `just card header`: notes go below the end marker.
//! Gisela, Blade of Goldnight {4}{R}{W}{W}
//! Legendary Creature — Angel, 5/5
//!
//! Flying, first strike
//! If a source would deal damage to an opponent or a permanent an opponent controls, that source
//! deals double that damage to that player or permanent instead.
//! If a source would deal damage to you or a permanent you control, prevent half that damage,
//! rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiselaBladeOfGoldnight
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::replacing(&damage_times(
            &const {
                DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Both(
                        Players::EachOpponent,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::EachOpponent),
                        },
                    )),
                    combat: None,
                }
            },
            2,
        )),
        Ability::replacing(&Replacement::prevents_half_damage_matching(
            &const {
                DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Both(
                        Players::You,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::You),
                        },
                    )),
                    combat: None,
                }
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
