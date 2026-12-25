// Generated from the card store by `just card header`: notes go below the end marker.
//! Skinthinner {1}{B}
//! Creature — Zombie, 2/1
//!
//! Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 72304c7f69c3, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skinthinner
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{B}{B}")))])
    .card();
