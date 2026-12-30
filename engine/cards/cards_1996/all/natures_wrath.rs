// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Wrath {4}{G}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {G}.
//! Whenever a player puts an Island or blue permanent onto the battlefield, that player sacrifices
//! an Island or blue permanent of their choice.
//! Whenever a player puts a Swamp or black permanent onto the battlefield, that player sacrifices a
//! Swamp or black permanent of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const ISLAND_OR_BLUE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Island),
    Filter::Colors(Colors::BLUE),
]);

const SWAMP_OR_BLACK: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Swamp),
    Filter::Colors(Colors::BLACK),
]);

pub static CARD: CardDef =
    Printed::NaturesWrath
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}"))),
            Ability::triggered(&Trigger::of(
                TriggerEvent::PutOntoBattlefieldBy,
                Subject::A(ISLAND_OR_BLUE),
            ))
            .effect(&sacrifice_chosen(that_player(), ISLAND_OR_BLUE, 1)),
            Ability::triggered(&Trigger::of(
                TriggerEvent::PutOntoBattlefieldBy,
                Subject::A(SWAMP_OR_BLACK),
            ))
            .effect(&sacrifice_chosen(that_player(), SWAMP_OR_BLACK, 1)),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
