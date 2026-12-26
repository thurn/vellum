// Generated from the card store by `just card header`: notes go below the end marker.
//! Channeled Force {2}{U}{R}
//! Instant
//!
//! As an additional cost to cast this spell, discard X cards.
//! Target player draws X cards. Channeled Force deals X damage to up to one target creature or
//! planeswalker.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChanneledForce
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            ),
        ])
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: x(),
            },
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: x(),
            },
        ]))])
    .card();
