// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifebane Zombie {1}{B}{B}
//! Creature — Zombie Warrior, 3/1
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! When this creature enters, target opponent reveals their hand. You choose a green or white
//! creature card from it and exile that card.
// End of the generated card header.
// Provisional (unread 01dcdd662f96, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifebaneZombie
    .keywords(Keywords::INTIMIDATE)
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
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::GREEN),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::WHITE),
                        ]),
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
