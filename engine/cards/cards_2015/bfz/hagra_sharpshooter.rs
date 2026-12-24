// Generated from the card store by `just card header`: notes go below the end marker.
//! Hagra Sharpshooter {2}{B}
//! Creature — Human Assassin Ally, 2/2
//!
//! {4}{B}: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 9520ee7e1bba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HagraSharpshooter
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{B}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
