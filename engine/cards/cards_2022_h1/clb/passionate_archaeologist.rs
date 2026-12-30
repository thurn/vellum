// Generated from the card store by `just card header`: notes go below the end marker.
//! Passionate Archaeologist {1}{R}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever you cast a spell from exile, this creature deals
//! damage equal to that spell's mana value to target opponent."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PassionateArchaeologist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .grants(&[Ability::triggered(
        &const { Trigger::casts_from(Players::You, Filter::Any, Zone::Exile) },
    )
    .target(&TargetSpec::opponent())
    .effect(&Effect::DealDamage {
        to: Recipients::Players(target_player()),
        amount: Amount::ManaValue(Objects::TriggeredOn),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
