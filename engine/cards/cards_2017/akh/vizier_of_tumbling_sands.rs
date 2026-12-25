// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of Tumbling Sands {2}{U}
//! Creature — Human Cleric, 1/3
//!
//! {T}: Untap another target permanent.
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
//! When you cycle this card, untap target permanent.
// End of the generated card header.
// Provisional (unread 6b764c11411b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfTumblingSands
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&Effect::Untap(target())),
        Ability::cycling(mana("{1}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Untap(target())),
    ])
    .card();
