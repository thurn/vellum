// Generated from the card store by `just card header`: notes go below the end marker.
//! Anurid Scavenger {2}{G}
//! Creature — Frog Beast, 3/3
//!
//! Protection from black
//! At the beginning of your upkeep, sacrifice this creature unless you put a card from your
//! graveyard on the bottom of your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BOTTOM_ONE: Effect = sequence(&[
    choose_cards_among(you(), graveyard_of(&Players::You), 1),
    put_into_library(those(), LibraryPosition::BottomAnyOrder),
]);

pub static CARD: CardDef = Printed::AnuridScavenger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[
                may(you(), &BOTTOM_ONE),
                if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
            ]),
            &sacrifice(this()),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
