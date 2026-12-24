// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Whelp {3}{R}
//! Artifact Creature — Dragon, 0/0
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
//! Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread 6f71ebe45f17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundWhelp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::modular(2),
        Ability::modular_dies(),
    ])
    .card();
