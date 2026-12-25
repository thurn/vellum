// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Geysermage {2}{U}
//! Creature — Human Wizard, 3/2
//!
//! Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
//! When this creature enters, if it was kicked, return up to one other target creature to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread f45931a9b7ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningGeysermage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
