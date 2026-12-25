// Generated from the card store by `just card header`: notes go below the end marker.
//! Rona's Vortex {U}
//! Instant
//!
//! Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
//! Return target creature or planeswalker you don't control to its owner's hand. If this spell was
//! kicked, put that permanent on the bottom of its owner's library instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RonasVortex
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ]),
        ))
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &put_into_library(target(), LibraryPosition::Bottom),
            &return_to_hand(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Permanent)),
        (3, Reference::It),
    ])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
