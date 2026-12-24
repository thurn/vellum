// Generated from the card store by `just card header`: notes go below the end marker.
//! Resounding Wave {2}{U}
//! Instant
//!
//! Return target permanent to its owner's hand.
//! Cycling {5}{W}{U}{B} ({5}{W}{U}{B}, Discard this card: Draw a card.)
//! When you cycle this card, return two target permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread 2a1e242a8307, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoundingWave
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
        Ability::cycling(mana("{5}{W}{U}{B}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
