// Generated from the card store by `just card header`: notes go below the end marker.
//! Resounding Silence {3}{W}
//! Instant
//!
//! Exile target attacking creature.
//! Cycling {5}{G}{W}{U} ({5}{G}{W}{U}, Discard this card: Draw a card.)
//! When you cycle this card, exile up to two target attacking creatures.
// End of the generated card header.
// Provisional (unread daefd1f71c4f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoundingSilence
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&exile(target())),
        Ability::cycling(mana("{5}{G}{W}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&exile(target())),
    ])
    .card();
