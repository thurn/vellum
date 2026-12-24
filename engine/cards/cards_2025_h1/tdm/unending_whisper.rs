// Generated from the card store by `just card header`: notes go below the end marker.
//! Unending Whisper {U}
//! Sorcery
//!
//! Draw a card.
//! Harmonize {5}{U} (You may cast this card from your graveyard for its harmonize cost. You may tap
//! a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnendingWhisper
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::harmonize(mana("{5}{U}"))])
    .card();
