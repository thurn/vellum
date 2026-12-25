// Generated from the card store by `just card header`: notes go below the end marker.
//! Solar Blast {3}{R}
//! Instant
//!
//! Solar Blast deals 3 damage to any target.
//! Cycling {1}{R}{R} ({1}{R}{R}, Discard this card: Draw a card.)
//! When you cycle this card, you may have it deal 1 damage to any target.
// End of the generated card header.
// Provisional (unread 69b540462e13, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolarBlast
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::cycling(mana("{1}{R}{R}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::any_target())
            .effect(&may(you(), &deal_damage_to_any_target(1))),
    ])
    .card();
