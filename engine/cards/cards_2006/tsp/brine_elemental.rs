// Generated from the card store by `just card header`: notes go below the end marker.
//! Brine Elemental {4}{U}{U}
//! Creature — Elemental, 5/4
//!
//! Morph {5}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, each opponent skips their next untap step.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrineElemental
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&Effect::Keyword(
            &KeywordEffect::NextTime(NextTime::SkipUntapStep(each_opponent())),
        )),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}{U}{U}")))])
    .card();
