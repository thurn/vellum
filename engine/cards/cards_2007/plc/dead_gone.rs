// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead {R}
//! Instant
//!
//! Dead deals 2 damage to target creature.
//!
//! Gone {2}{R}
//! Instant
//!
//! Return target creature you don't control to its owner's hand.
// End of the generated card header.
// Provisional (unread d15284f34373, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DeadGone,
    PrintedShape::Dead,
    &[
        Printed::Dead.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        )]),
        Printed::Gone.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);
