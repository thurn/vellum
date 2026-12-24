// Generated from the card store by `just card header`: notes go below the end marker.
//! Nessian Demolok {3}{G}{G}
//! Creature — Beast, 3/3
//!
//! Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, destroy target noncreature permanent.
// End of the generated card header.
// Provisional (unread 0ab16c600528, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NessianDemolok
    .abilities(&[
        Ability::tribute(3),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&destroy(target())),
    ])
    .card();
