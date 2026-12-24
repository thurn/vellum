// Generated from the card store by `just card header`: notes go below the end marker.
//! Ureni's Rebuff {1}{U}
//! Sorcery
//!
//! Return target creature to its owner's hand.
//! Harmonize {5}{U} (You may cast this card from your graveyard for its harmonize cost. You may tap
//! a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrenisRebuff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::harmonize(mana("{5}{U}"))])
    .card();
