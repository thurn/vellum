// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearth Kami {1}{R}
//! Creature — Spirit, 2/1
//!
//! {X}, Sacrifice this creature: Destroy target artifact with mana value X.
// End of the generated card header.
// Provisional (unread 58b2a6dae3c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HearthKami
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_is_x()]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
