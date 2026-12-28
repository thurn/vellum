// Generated from the card store by `just card header`: notes go below the end marker.
//! Forge Armor {4}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact.
//! Put X +1/+1 counters on target creature, where X is the sacrificed artifact's mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgeArmor
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        })])
    .card();
