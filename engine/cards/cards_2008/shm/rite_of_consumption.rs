// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Consumption {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Rite of Consumption deals damage equal to the sacrificed creature's power to target player or
//! planeswalker. You gain life equal to the damage dealt this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfConsumption
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();
