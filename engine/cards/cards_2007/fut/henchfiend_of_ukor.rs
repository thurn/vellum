// Generated from the card store by `just card header`: notes go below the end marker.
//! Henchfiend of Ukor {3}{R}
//! Creature — Ogre, 3/2
//!
//! Haste
//! Echo {1}{B} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {B/R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a474820de027, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HenchfiendOfUkor
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::echo(mana("{1}{B}")),
        Ability::activated(Cost::mana(mana("{B/R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
