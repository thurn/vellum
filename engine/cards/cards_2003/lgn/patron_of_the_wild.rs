// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Wild {G}
//! Creature — Elf, 1/1
//!
//! Morph {2}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, target creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread a53022ebbb64, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheWild
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{G}")))])
    .card();
