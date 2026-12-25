// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Dismissal {U}
//! Instant
//!
//! Return target creature or enchantment an opponent controls to its owner's hand.
// End of the generated card header.
// Provisional (unread d03fdfbb8888, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SternDismissal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
