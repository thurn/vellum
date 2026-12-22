// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Effigy {R}
//! Creature — Elemental, 2/2
//!
//! Haste
//! At the beginning of your end step, return this creature to its owner's hand. (Return it only if
//! it's on the battlefield.)
//! {2}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 8c42a1108198: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingEffigy
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&return_to_hand(this())),
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
