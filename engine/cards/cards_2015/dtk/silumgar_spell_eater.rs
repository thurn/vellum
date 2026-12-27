// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar Spell-Eater {2}{U}
//! Creature — Snake Wizard, 2/3
//!
//! Megamorph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, counter target spell unless its controller pays {3}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarSpellEater
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{4}{U}")))])
    .card();
