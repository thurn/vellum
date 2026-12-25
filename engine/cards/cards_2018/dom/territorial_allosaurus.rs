// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Allosaurus {2}{G}{G}
//! Creature — Dinosaur, 5/5
//!
//! Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
//! When this creature enters, if it was kicked, it fights another target creature.
// End of the generated card header.
// Provisional (unread b5276023c4f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialAllosaurus
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&fight(this(), target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
