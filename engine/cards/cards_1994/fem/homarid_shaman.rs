// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid Shaman {2}{U}{U}
//! Creature — Homarid Shaman, 2/1
//!
//! {U}: Tap target green creature.
// End of the generated card header.
// Phase draft 5ff021d29c87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
