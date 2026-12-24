// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Throwback {4}{G}{G}
//! Creature — Beast, 3/3
//!
//! Amplify 2 (As this creature enters, put two +1/+1 counters on it for each Beast card you reveal
//! in your hand.)
//! Provoke (Whenever this creature attacks, you may have target creature defending player controls
//! untap and block it if able.)
// End of the generated card header.
// Provisional (unread 119cda4c5dfd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralThrowback
    .abilities(&[Ability::amplify(2), Ability::PROVOKE])
    .card();
