// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Larcenist {W}{U}{B}
//! Creature — Bird Rogue, 2/1
//!
//! Flying
//! When this creature enters, target opponent reveals their hand. You choose an artifact, instant,
//! or sorcery card from it and exile that card.
// End of the generated card header.
// Provisional (unread 1cb7a515d012, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbleLarcenist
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
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::INSTANT),
                        Filter::Types(Types::SORCERY),
                    ]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::And])
        .refers(&[
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();
