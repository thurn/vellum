// Generated from the card store by `just card header`: notes go below the end marker.
//! Veiled Sentry {U}
//! Enchantment
//!
//! When an opponent casts a spell, if this permanent is an enchantment, it becomes an Illusion
//! creature with power and toughness each equal to that spell's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeiledSentry
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(
                        &Amount::ManaValue(Objects::TriggeredOn),
                        &Amount::ManaValue(Objects::TriggeredOn),
                    ),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Illusion),
                ],
                Duration::Indefinite,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
