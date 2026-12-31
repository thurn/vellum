// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun Droplet {2}
//! Artifact
//!
//! Whenever you're dealt damage, put that many charge counters on this artifact.
//! At the beginning of each upkeep, you may remove a charge counter from this artifact. If you do,
//! you gain 1 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunDroplet
    .abilities(&[
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, false)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Charge,
                count: Amount::Carried,
            },
        ),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                may(you(), &remove_counters(this(), CounterKind::Charge, 1)),
                if_then(Condition::Did, &gain_life(you(), 1)),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DROPLET: &str = Card::SunDroplet;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("damage becomes counters that each upkeep turns back into life")
                .interaction(&[BOLT])
                .battlefield(P0, &[DROPLET, Card::Mountain])
                .hand(P0, &[BOLT])
                .library(P0, &[Card::Island; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.casts(BOLT),
                    ME.targets_player(ME),
                    Resolve,
                    Resolve,
                    ME.life(17),
                    ME.counters(DROPLET, CounterKind::Charge, 3),
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    ME.yes(),
                    ME.life(18),
                    ME.counters(DROPLET, CounterKind::Charge, 2),
                ]),
            Scenario::new("an upkeep with no charge counter asks nothing")
                .battlefield(P0, &[DROPLET])
                .library(P0, &[Card::Island; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[advance_to(2, TurnStep::Upkeep), Resolve, ME.life(20)]),
        ];
}
