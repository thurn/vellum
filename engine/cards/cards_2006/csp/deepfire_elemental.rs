// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepfire Elemental {4}{B}{R}
//! Creature — Elemental, 4/4
//!
//! {X}{X}{1}: Destroy target artifact or creature with mana value X.
// End of the generated card header.
// Provisional (unread aa8a97d64420, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepfireElemental
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{X}{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                mana_value_is_x(),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
