// Generated from the card store by `just card header`: notes go below the end marker.
//! Devastation Tide {3}{U}{U}
//! Sorcery
//!
//! Return all nonland permanents to their owners' hands.
//! Miracle {1}{U} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (unread 571a9bdefe80, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevastationTide
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{1}{U}"))])
    .card();
