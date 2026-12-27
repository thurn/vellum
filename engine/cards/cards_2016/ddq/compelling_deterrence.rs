// Generated from the card store by `just card header`: notes go below the end marker.
//! Compelling Deterrence {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. Then that player discards a card if you
//! control a Zombie.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompellingDeterrence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Zombie),
                        Filter::Whose(&Players::You),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &discard(Players::OwnerOf(target()), 1),
            ),
        ]))])
    .card();
