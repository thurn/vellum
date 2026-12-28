// Generated from the card store by `just card header`: notes go below the end marker.
//! Slithery Stalker {1}{B}{B}
//! Creature — Nightmare Horror, 1/1
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! When this creature enters, exile target green or white creature an opponent controls.
//! When this creature leaves the battlefield, return the exiled card to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlitheryStalker
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::AnyOf(&[
                        Filter::Colors(Colors::GREEN),
                        Filter::Colors(Colors::WHITE),
                    ]),
                ]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
