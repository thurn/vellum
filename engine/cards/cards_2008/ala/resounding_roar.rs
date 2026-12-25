// Generated from the card store by `just card header`: notes go below the end marker.
//! Resounding Roar {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn.
//! Cycling {5}{R}{G}{W} ({5}{R}{G}{W}, Discard this card: Draw a card.)
//! When you cycle this card, target creature gets +6/+6 until end of turn.
// End of the generated card header.
// Provisional (unread 40e3cd8300d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoundingRoar
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{5}{R}{G}{W}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(6, 6)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
