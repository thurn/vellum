// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel of Lost Lore {1}{G}{G}
//! Creature — Elf Knight, 3/4
//!
//! When this creature enters, choose one or more —
//! • Return target card you own in exile that has an Adventure to your hand.
//! • Put target card you don't own in exile that has an Adventure on the bottom of its owner's
//! library.
//! • Exile target player's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelOfLostLore
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::exiled_card(Filter::All(&[
                        Filter::Owned(&Players::You),
                        Filter::HasAdventure,
                    ]))],
                ),
                Mode::new(
                    &put_into_library(target(), LibraryPosition::Bottom),
                    &[TargetSpec::exiled_card(Filter::All(&[
                        Filter::Not(&Filter::Owned(&Players::You)),
                        Filter::HasAdventure,
                    ]))],
                ),
                Mode::new(
                    &exile(graveyard_of(&target_player())),
                    &[TargetSpec::player()],
                ),
            ],
        )),
    ])
    .card();
