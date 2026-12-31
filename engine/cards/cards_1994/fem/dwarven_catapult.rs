// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Catapult {X}{R}
//! Instant
//!
//! Dwarven Catapult deals X damage divided evenly, rounded down, among all creatures target
//! opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURES: Objects =
    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::DwarvenCatapult
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(THEIR_CREATURES),
            amount: Amount::Quotient(&Amount::X, &Amount::Count(&THEIR_CREATURES)),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Five damage among three creatures deals one to each")
            .battlefield(P0, &[Card::Mountain; 6])
            .hand(P0, &[Card::DwarvenCatapult])
            .battlefield(P1, &[Card::GoblinPiker; 3])
            .actions(&[
                ME.casts(Card::DwarvenCatapult),
                ME.x(5),
                Resolve,
                THEM.controls(Card::GoblinPiker, 0),
            ]),
        Scenario::new("More creatures than X means no damage")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[Card::DwarvenCatapult])
            .battlefield(P1, &[Card::GoblinPiker; 3])
            .actions(&[
                ME.casts(Card::DwarvenCatapult),
                ME.x(2),
                Resolve,
                THEM.controls(Card::GoblinPiker, 3),
            ]),
    ];
}
