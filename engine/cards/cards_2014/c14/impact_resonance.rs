// Generated from the card store by `just card header`: notes go below the end marker.
//! Impact Resonance {1}{R}
//! Instant
//!
//! Impact Resonance deals X damage divided as you choose among any number of target creatures,
//! where X is the greatest amount of damage dealt by a source to a permanent or player this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::ImpactResonance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
            amount: Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&Amount::GreatestDamageThisTurn),
            },
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESONANCE: &str = Card::ImpactResonance;
    const BOLT: &str = Card::LightningBolt;

    const fn share(n: u64) -> Action {
        ME.answers(DecisionKind::ChooseObject, Pick::Number { n })
    }

    const READY: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Mountain; 6])
        .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature]);
    pub const SCENARIOS: &[Scenario] = &[
        READY
            .titled("X is the most one source dealt at once and is divided as the spell is cast")
            .interaction(&[BOLT])
            .hand(P0, &[RESONANCE, BOLT, BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
                ME.casts(RESONANCE),
                ME.target_count(2),
                ME.targets(Prop::GreenCreature),
                share(2),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.controls(Prop::GreenWhiteCreature, 1),
            ]),
        READY
            .titled("With no damage dealt this turn it is cast without a target")
            .hand(P0, &[RESONANCE])
            .actions(&[
                ME.casts(RESONANCE),
                Resolve,
                ME.has(Zone::Graveyard, RESONANCE, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
