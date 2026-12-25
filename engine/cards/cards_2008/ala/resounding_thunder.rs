// Generated from the card store by `just card header`: notes go below the end marker.
//! Resounding Thunder {2}{R}
//! Instant
//!
//! Resounding Thunder deals 3 damage to any target.
//! Cycling {5}{B}{R}{G} ({5}{B}{R}{G}, Discard this card: Draw a card.)
//! When you cycle this card, it deals 6 damage to any target.
// End of the generated card header.
// Provisional (unread 6d73d727c840, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoundingThunder
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::cycling(mana("{5}{B}{R}{G}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(6)),
    ])
    .card();
