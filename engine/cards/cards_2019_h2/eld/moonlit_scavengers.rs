// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlit Scavengers {5}{U}
//! Creature — Merfolk Rogue, 4/5
//!
//! When this creature enters, if you control an artifact or enchantment, return target creature an
//! opponent controls to its owner's hand.
// End of the generated card header.
// Provisional (unread 2bf64293f313, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonlitScavengers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
