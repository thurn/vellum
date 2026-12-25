// Generated from the card store by `just card header`: notes go below the end marker.
//! Travel Preparations {1}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on each of up to two target creatures.
//! Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 942dd8553be4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TravelPreparations
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{W}"),
        parts: &[],
    }])
    .card();
