// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Vorine {3}{G}
//! Creature — Cat Beast, 3/2
//!
//! Provoke (Whenever this creature attacks, you may have target creature defending player controls
//! untap and block it if able.)
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread 7a16cd67e646, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanVorine
    .abilities(&[
        Ability::PROVOKE,
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
    ])
    .card();
