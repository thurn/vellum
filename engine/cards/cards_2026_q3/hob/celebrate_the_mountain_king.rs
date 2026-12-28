// Generated from the card store by `just card header`: notes go below the end marker.
//! Celebrate the Mountain-king {3}{W}
//! Enchantment
//!
//! When this enchantment enters, for each opponent, exile up to one target nonland permanent that
//! player controls until this enchantment leaves the battlefield.
//! When this enchantment enters, recruit. (Draw a card, then discard a card. If you discarded a
//! nonland card, create a 1/1 white Human Soldier creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::CelebrateTheMountainKing
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .for_each_opponent(),
            )
            .effect(&exile_until_this_leaves(target())),
        when_enters(&recruit()),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
