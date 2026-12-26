// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitesail Freebooter {1}{B}
//! Creature — Human Pirate, 1/2
//!
//! Flying
//! When this creature enters, target opponent reveals their hand. You choose a noncreature, nonland
//! card from it. Exile that card until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitesailFreebooter
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                        Filter::Not(&Filter::Types(Types::LAND)),
                    ]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile_until_this_leaves(those()),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
