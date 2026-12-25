// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Tethers {3}{U}
//! Instant
//!
//! Tap up to four target creatures.
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
//! When you cycle this card, you may tap target creature.
// End of the generated card header.
// Provisional (unread a736bc1a716c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChokingTethers
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                4,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(target())),
        Ability::cycling(mana("{1}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Tap(target()))),
    ])
    .card();
