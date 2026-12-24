// Generated from the card store by `just card header`: notes go below the end marker.
//! Pelia, Immortal Innovator {3}{U}
//! Legendary Creature — Lanthanite Artificer, 3/3
//!
//! When Pelia enters, return target creature an opponent controls to its owner's hand.
// End of the generated card header.
// Provisional (unread 279979abaae6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeliaImmortalInnovator
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
