// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodlord of Vaasgoth {3}{B}{B}
//! Creature — Vampire Warrior, 3/3
//!
//! Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1
//! counters on it.)
//! Flying
//! Whenever you cast a Vampire creature spell, it gains bloodthirst 3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::grant_spell_ability;

const VAMPIRE_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Vampire),
]);
const GRANT_BLOODTHIRST: KeywordEffect = grant_spell_ability(Objects::TriggeredOn, 0);

pub static CARD: CardDef = Printed::BloodlordOfVaasgoth
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::bloodthirst(3),
        Ability::triggered(&const { Trigger::casts(Players::You, VAMPIRE_CREATURE) })
            .effect(&Effect::Keyword(&GRANT_BLOODTHIRST)),
    ])
    .grants(&[Ability::bloodthirst(3)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
