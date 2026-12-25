// Generated from the card store by `just card header`: notes go below the end marker.
//! Horned Loch-Whale {4}{U}{U}
//! Creature — Whale, 6/6
//!
//! Flash
//! Ward {2}
//! This creature enters tapped unless it's your turn.
//!
//! Lagoon Breach {1}{U}
//! Instant — Adventure
//!
//! The owner of target attacking creature you don't control puts it on their choice of the top or
//! bottom of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HornedLochWhale,
    PrintedShape::HornedLochWhale,
    &[
        Printed::HornedLochWhale
            .keywords(Keywords::FLASH)
            .abilities(&[
                Ability::ward(Cost::mana(mana("{2}"))),
                Ability::replacing(&Replacement::ENTERS_TAPPED)
                    .only_if(&Condition::Not(&Condition::TurnOf(Players::You))),
            ]),
        Printed::LagoonBreach.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))]),
    ],
);
