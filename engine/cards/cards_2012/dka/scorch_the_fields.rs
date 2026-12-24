// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorch the Fields {4}{R}
//! Sorcery
//!
//! Destroy target land. Scorch the Fields deals 1 damage to each Human creature.
// End of the generated card header.
// Provisional (unread 4385e243740b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchTheFields
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Human),
                ]))),
                amount: Amount::Fixed(1),
            },
        ]))])
    .card();
