// Generated from the card store by `just card header`: notes go below the end marker.
//! Open Communications {U}
//! Sorcery
//!
//! Draw a card.
//! Beam me up {2}{U} (You may cast this card from your graveyard for {2}{U} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpenCommunications
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::beam_me_up(mana("{2}{U}"))])
    .card();
