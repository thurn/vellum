// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruptive Pitmage {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Counter target spell unless its controller pays {1}.
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread 2d5fc8619b09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptivePitmage
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
