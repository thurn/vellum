// Generated from the card store by `just card header`: notes go below the end marker.
//! Balance {1}{W}
//! Sorcery
//!
//! Each player chooses a number of lands they control equal to the number of lands controlled by
//! the player who controls the fewest, then sacrifices the rest. Players discard cards and
//! sacrifice creatures the same way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Balance
    .abilities(&[Ability::spell().effect(&balance_discarding_first())])
    .card();
