// Generated from the card store by `just card header`: notes go below the end marker.
//! Lowland Basilisk {2}{G}
//! Creature — Basilisk, 1/3
//!
//! Whenever this creature deals damage to a creature, destroy that creature at end of combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::LowlandBasilisk
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&delay_with(1, Objects::TriggeredOn)),
        // The delayed ability the first creates (ability 1).
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&destroy(Objects::Carried)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
