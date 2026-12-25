// Generated from the card store by `just card header`: notes go below the end marker.
//! Icefeather Aven {G}{U}
//! Creature — Bird Shaman, 2/2
//!
//! Flying
//! Morph {1}{G}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, you may return another target creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 56025ba1d331, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcefeatherAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&may(you(), &return_to_hand(target())))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{G}{U}")))])
    .card();
