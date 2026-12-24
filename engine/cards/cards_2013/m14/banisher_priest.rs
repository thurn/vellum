// Generated from the card store by `just card header`: notes go below the end marker.
//! Banisher Priest {1}{W}{W}
//! Creature — Human Cleric, 2/2
//!
//! When this creature enters, exile target creature an opponent controls until this creature leaves
//! the battlefield.
// End of the generated card header.
// Provisional (unread 14aa7b66c7da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanisherPriest
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
