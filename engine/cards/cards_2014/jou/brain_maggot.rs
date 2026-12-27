// Generated from the card store by `just card header`: notes go below the end marker.
//! Brain Maggot {1}{B}
//! Enchantment Creature — Insect, 1/1
//!
//! When this creature enters, target opponent reveals their hand and you choose a nonland card from
//! it. Exile that card until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrainMaggot
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile_until_this_leaves(those()),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::And, Join::Stop])
        .refers(&[
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();
