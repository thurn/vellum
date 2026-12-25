// Generated from the card store by `just card header`: notes go below the end marker.
//! March of Swirling Mist {X}{U}
//! Instant
//!
//! As an additional cost to cast this spell, you may exile any number of blue cards from your hand.
//! This spell costs {2} less to cast for each card exiled this way.
//! Up to X target creatures phase out. (While they're phased out, they're treated as though they
//! don't exist. Each one phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfSwirlingMist
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&phase_out(target()))])
    .casting(&[CastingOption::ReducingExileFromHand {
        filter: Filter::Colors(Colors::BLUE),
        less: 2,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("March of Swirling Mist with X at 2 phases out two of three creatures")
                .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
                .battlefield(
                    P1,
                    &[
                        Prop::GreenCreature,
                        Prop::GreenWhiteCreature,
                        Prop::ColorlessCreature,
                    ],
                )
                .hand(P0, &[Card::MarchOfSwirlingMist])
                .actions(&[
                    ME.casts(Card::MarchOfSwirlingMist),
                    ME.x(2),
                    ME.target_count(2),
                    ME.targets(Prop::GreenCreature),
                    ME.targets(Prop::GreenWhiteCreature),
                    Resolve,
                    THEM.controls(Prop::GreenCreature, 0),
                    THEM.controls(Prop::GreenWhiteCreature, 0),
                    THEM.controls(Prop::ColorlessCreature, 1),
                ]),
        ];
}
