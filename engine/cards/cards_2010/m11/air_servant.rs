// Generated from the card store by `just card header`: notes go below the end marker.
//! Air Servant {4}{U}
//! Creature — Elemental, 4/3
//!
//! Flying
//! {2}{U}: Tap target creature with flying.
// End of the generated card header.
// Provisional (unread a475668c649d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirServant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
