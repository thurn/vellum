// Generated from the card store by `just card header`: notes go below the end marker.
//! Saw in Half {2}{B}
//! Instant
//!
//! Destroy target creature. If that creature dies this way, its controller creates two tokens that
//! are copies of that creature, except their power is half that creature's power and their
//! toughness is half that creature's toughness. Round up each time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SawInHalf
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Is(those(), Filter::InZone(Zone::Graveyard)),
                &create_copies_arriving(
                    controller_of(target()),
                    target(),
                    Amount::Fixed(2),
                    Some(ExceptIx::new(0)),
                    &Arrival::NONE,
                ),
            ),
        ]))])
    .excepts(&[CopyException(&[CopyChange::HalfLastPowerToughnessUp])])
    .card();
