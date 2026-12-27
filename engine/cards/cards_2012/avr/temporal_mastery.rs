// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Mastery {5}{U}{U}
//! Sorcery
//!
//! Take an extra turn after this one. Exile Temporal Mastery.
//! Miracle {1}{U} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (unread 62b11d91c3d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalMastery
    .abilities(&[
        Ability::spell().effect(&sequence(&[extra_turn(you()), exile(this())])),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{1}{U}"))])
    .card();
