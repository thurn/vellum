// Generated from the card store by `just card header`: notes go below the end marker.
//! Blistering Firecat {1}{R}{R}{R}
//! Creature — Elemental Cat, 7/1
//!
//! Trample, haste
//! At the beginning of the end step, sacrifice this creature.
//! Morph {R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 307ac06b4a7f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlisteringFirecat
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{R}{R}")))])
    .card();
