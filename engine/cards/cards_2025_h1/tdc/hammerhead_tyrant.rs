// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammerhead Tyrant {4}{U}{U}
//! Creature — Dragon, 6/6
//!
//! Flying
//! Whenever you cast a spell, return up to one target nonland permanent an opponent controls with
//! mana value less than or equal to that spell's mana value to its owner's hand.
// End of the generated card header.
// Provisional (unread fdbdf4fe9262, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerheadTyrant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
                    ),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
