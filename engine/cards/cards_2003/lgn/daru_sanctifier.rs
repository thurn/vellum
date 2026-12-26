// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Sanctifier {3}{W}
//! Creature — Human Cleric, 1/4
//!
//! Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, destroy target enchantment.
// End of the generated card header.
// Provisional (unread 9ff7b1ea99ec, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaruSanctifier
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{W}")))])
    .card();
