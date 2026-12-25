// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorion, Wise Mentor {G}{W}{U}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Vigilance
//! Whenever you cast an Adventure spell, you may copy it. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread 9584eb6c3434, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorionWiseMentor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Adventure),
    ))
    .effect(&may(you(), &copy_spell(Objects::TriggeredOn)))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
