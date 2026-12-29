// Generated from the card store by `just card header`: notes go below the end marker.
//! Eiganjo Dynastorian {2}{W}
//! Creature — Fox Advisor, 2/3
//!
//! Vigilance
//! Whenever you attack with two or more creatures, this creature becomes prepared. (While it's
//! prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Replenish {3}{W}
//! Sorcery
//!
//! Return all enchantment cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    card_with_shape(
        Card::EiganjoDynastorianReplenish,
        PrintedShape::EiganjoDynastorian,
        &[
            Printed::EiganjoDynastorian
                .keywords(Keywords::VIGILANCE)
                .abilities(&[Ability::triggered(&Trigger::attack_with(
                    Players::You,
                    creature(),
                    Declared::at_least(2),
                ))
                .effect(&Effect::SetPrepared {
                    objects: this(),
                    prepared: true,
                })]),
            Printed::Replenish.abilities(&[Ability::spell().effect(&return_to_battlefield(
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::ENCHANTMENT)),
            ))]),
        ],
    );

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
