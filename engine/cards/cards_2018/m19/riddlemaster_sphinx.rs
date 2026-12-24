// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddlemaster Sphinx {4}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, you may return target creature an opponent controls to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread f9d554c5f8d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiddlemasterSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
