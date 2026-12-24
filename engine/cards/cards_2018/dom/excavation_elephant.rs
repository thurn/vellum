// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavation Elephant {4}{W}
//! Creature — Elephant, 3/5
//!
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! When this creature enters, if it was kicked, return target artifact card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread 8abfabad0e95, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExcavationElephant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
