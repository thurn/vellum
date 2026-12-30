// Generated from the card store by `just card header`: notes go below the end marker.
//! Enigma Thief {5}{U}{U}
//! Creature — Sphinx Rogue, 5/5
//!
//! Prowl {3}{U} (You may cast this spell for its prowl cost if you dealt combat damage to a player
//! this turn with a Sphinx or Rogue.)
//! Flying
//! When this creature enters, for each opponent, return up to one target nonland permanent that
//! player controls to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnigmaThief
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .for_each_opponent(),
        )
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{3}{U}"))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
