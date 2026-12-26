// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodcloaker {5}{G}
//! Creature — Elf, 3/3
//!
//! Morph {2}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, target creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 56c736a3ec79, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Woodcloaker
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{G}{G}")))])
    .card();
