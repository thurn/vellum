// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanishment {4}{U}
//! Instant
//!
//! Put target nonland permanent on top of its owner's library.
//! Miracle {U} (You may cast this card for its miracle cost when you draw it if it's the first card
//! you drew this turn.)
// End of the generated card header.
// Provisional (unread 3b8eb7add159, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vanishment
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::miracle(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Miracle(mana("{U}"))])
    .card();
