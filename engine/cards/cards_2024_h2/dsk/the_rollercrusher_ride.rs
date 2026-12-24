// Generated from the card store by `just card header`: notes go below the end marker.
//! The Rollercrusher Ride {X}{2}{R}
//! Legendary Enchantment
//!
//! Delirium — If a source you control would deal noncombat damage to a permanent or player while
//! there are four or more card types among cards in your graveyard, it deals double that damage
//! instead.
//! When The Rollercrusher Ride enters, it deals X damage to each of up to X target creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::TheRollercrusherRide
    .abilities(&[
        Ability::replacing(&damage_times(
            &DamageMatch {
                source: yours(),
                to: None,
                combat: Some(false),
            },
            2,
        ))
        .only_if(&DELIRIUM),
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::X,
        })
        .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
