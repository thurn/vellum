// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid Shaman {2}{U}{U}
//! Creature — Homarid Shaman, 2/1
//!
//! {U}: Tap target green creature.
// End of the generated card header.
// Provisional (unread 5ff021d29c87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomaridShaman
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
