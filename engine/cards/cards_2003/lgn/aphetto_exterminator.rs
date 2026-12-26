// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphetto Exterminator {2}{B}
//! Creature — Human Wizard, 3/1
//!
//! Morph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread 83be4ddf7296, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AphettoExterminator
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{B}")))])
    .card();
