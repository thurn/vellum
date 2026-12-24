// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneknitter {1}{B}
//! Creature — Zombie Cleric, 1/1
//!
//! {1}{B}: Regenerate target Zombie.
//! Morph {2}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 5236d820d1a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boneknitter
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Zombie),
        ))
        .effect(&regenerate(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{B}")))])
    .card();
