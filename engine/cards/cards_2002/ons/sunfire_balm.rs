// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunfire Balm {2}{W}
//! Instant
//!
//! Prevent the next 4 damage that would be dealt to any target this turn.
//! Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)
//! When you cycle this card, you may prevent the next 1 damage that would be dealt to any target
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SunfireBalm
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage_to_any_target(4)),
        Ability::cycling(mana("{1}{W}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::any_target())
            .effect(&may(
                you(),
                &prevent_next_damage(Recipients::target(SpecIx::new(0)), 1),
            )),
    ])
    .card();
