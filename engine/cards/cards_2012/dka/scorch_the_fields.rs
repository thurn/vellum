// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorch the Fields {4}{R}
//! Sorcery
//!
//! Destroy target land. Scorch the Fields deals 1 damage to each Human creature.
// End of the generated card header.
// Phase draft 4385e243740b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
