// Generated from the card store by `just card header`: notes go below the end marker.
//! Punk Frogs {3}{G/U}{G/U}
//! Creature — Frog Mutant Rebel, 4/5
//!
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
// End of the generated card header.
// Provisional (unread 439504760cd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunkFrogs
    .abilities(&[Ability::ward(Cost::mana(mana("{3}")))])
    .card();
