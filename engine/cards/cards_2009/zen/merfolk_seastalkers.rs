// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Seastalkers {3}{U}
//! Creature — Merfolk Scout, 2/3
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! {2}{U}: Tap target creature without flying.
// End of the generated card header.
// Provisional (unread 3d9974c84506, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkSeastalkers
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
