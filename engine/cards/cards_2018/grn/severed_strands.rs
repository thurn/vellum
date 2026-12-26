// Generated from the card store by `just card header`: notes go below the end marker.
//! Severed Strands {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! You gain life equal to the sacrificed creature's toughness. Destroy target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SeveredStrands
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
            },
            destroy(target()),
        ]))])
    .card();
