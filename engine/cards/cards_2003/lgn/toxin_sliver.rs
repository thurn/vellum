// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxin Sliver {3}{B}
//! Creature — Sliver, 3/3
//!
//! Whenever a Sliver deals combat damage to a creature, destroy that creature. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ToxinSliver
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::Subtype(Subtype::Sliver)),
        Dealing::Combat,
        DealtTo::Permanent(&creature()),
    ))
    .effect(&destroy_without_regeneration(that_card()))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
