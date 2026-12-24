// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Retainer {2}{U}{U}
//! Creature — Octopus, 2/3
//!
//! {U}{U}: Tap target creature without flying.
// End of the generated card header.
// Provisional (unread d0364eb27584, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidRetainer
    .abilities(&[Ability::activated(Cost::mana(mana("{U}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
