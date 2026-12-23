// Generated from the card store by `just card header`: notes go below the end marker.
//! Nessian Wilds Ravager {4}{G}{G}
//! Creature — Hydra, 6/6
//!
//! Tribute 6 (As this creature enters, an opponent of your choice may put six +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, you may have this creature fight another
//! target creature. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Phase draft f27fef3f3a19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NessianWildsRavager
    .abilities(&[
        Ability::tribute(6),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&may(you(), &fight(this(), target()))),
    ])
    .card();
