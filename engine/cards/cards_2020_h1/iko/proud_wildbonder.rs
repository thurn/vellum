// Generated from the card store by `just card header`: notes go below the end marker.
//! Proud Wildbonder {2}{R/G}{R/G}
//! Creature — Human Warrior, 4/3
//!
//! Trample
//! Creatures you control with trample have "You may have this creature assign its combat damage as
//! though it weren't blocked."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProudWildbonder
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            creature(),
            yours(),
            Filter::Keywords(Keywords::TRAMPLE),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::AsThoughUnblocked,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
