// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaleskin Plower {3}{R}
//! Creature — Beast, 3/2
//!
//! Morph {4}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, destroy target land.
// End of the generated card header.
// Provisional (unread 4605d889bf83, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaleskinPlower
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{R}")))])
    .card();
