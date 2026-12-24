// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Pulse {2}{B}{B}
//! Instant
//!
//! Target creature gets -4/-4 until end of turn.
//! Cycling {1}{B}{B} ({1}{B}{B}, Discard this card: Draw a card.)
//! When you cycle this card, you may have target creature get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 0e9919bf3550, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathPulse
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{1}{B}{B}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .card();
