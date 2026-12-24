// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Banneret {R}
//! Creature — Goblin Soldier, 1/1
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread efe1bc217343, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBanneret
    .abilities(&[
        Ability::mentor(),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
