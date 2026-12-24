// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstone Warrior {2}{R}{R}
//! Creature — Human Soldier Warrior, 1/3
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread d03517c91f1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstoneWarrior
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
