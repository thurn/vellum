// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Blade Askari {2}{R}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {2}: This creature becomes colorless until end of turn.
// End of the generated card header.
// Phase draft 9709806a3900: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingBladeAskari
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::SetColors(Colors::NONE)],
            Duration::EndOfTurn,
        )),
        Ability::flanking(),
    ])
    .card();
