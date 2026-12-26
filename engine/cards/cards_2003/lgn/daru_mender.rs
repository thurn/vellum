// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Mender {W}
//! Creature — Human Cleric, 1/1
//!
//! Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
//! When this creature is turned face up, regenerate target creature.
// End of the generated card header.
// Provisional (unread 44b44a2df45e, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaruMender
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{W}")))])
    .card();
