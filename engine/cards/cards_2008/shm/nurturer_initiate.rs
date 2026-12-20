// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurturer Initiate {G}
//! Creature — Elf Shaman, 1/1
//!
//! Whenever a player casts a green spell, you may pay {1}. If you do, target creature gets +1/+1
//! until end of turn.
// End of the generated card header.
// Phase draft 6bf1c494debd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NurturerInitiate
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::GREEN),
    ))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(
            if_you_do(),
            &modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
