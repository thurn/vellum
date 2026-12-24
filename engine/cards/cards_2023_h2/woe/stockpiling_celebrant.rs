// Generated from the card store by `just card header`: notes go below the end marker.
//! Stockpiling Celebrant {2}{W}
//! Creature — Dwarf Knight, 3/2
//!
//! When this creature enters, you may return another target nonland permanent you control to its
//! owner's hand. If you do, scry 2.
// End of the generated card header.
// Provisional (unread c1967427a09e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StockpilingCelebrant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&sequence(&[
            may(you(), &return_to_hand(target())),
            if_then(Condition::Did, &scry(you(), 2)),
        ]))])
    .card();
