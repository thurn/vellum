// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Outrider {2}{G}
//! Creature — Human Knight, 4/2
//!
//! {1}{G}: This creature can't be blocked by creatures with power 2 or less this turn.
// End of the generated card header.
// Provisional (unread 570459ecd8f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerdantOutrider
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&power_at_most(2))),
            Duration::EndOfTurn,
        )),
    ])
    .card();
