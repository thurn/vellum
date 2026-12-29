// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief Magistrate of Mercadia {4}{R}{W}
//! Legendary Creature — Human Noble, 3/3
//!
//! When Chief Magistrate of Mercadia enters, you become the monarch.
//! At the beginning of your upkeep, create a 2/1 red Goblin creature token with haste. Then if
//! you're the monarch, for each creature token you control, create a token that's a copy of it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = unprinted_token(
    "Goblin Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Goblin]),
    Colors::RED,
    Some((2, 1)),
)
.keywords(Keywords::HASTE)
.card();

pub static CARD: CardDef = Printed::ChiefMagistrateOfMercadia
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            create_tokens(you(), &GOBLIN, 1),
            if_then(
                Condition::Holds(Players::You, PlayerDesignation::Monarch),
                &create_copies_for_controllers(permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Token,
                ]))),
            ),
        ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH, &GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
