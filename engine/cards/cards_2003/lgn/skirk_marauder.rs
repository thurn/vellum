// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Marauder {1}{R}
//! Creature — Goblin, 2/1
//!
//! Morph {2}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, it deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 53af45410744, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirkMarauder
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{R}")))])
    .card();
