// Generated from the card store by `just card header`: notes go below the end marker.
//! Nivmagus Elemental {U/R}
//! Creature — Elemental, 1/2
//!
//! Exile an instant or sorcery spell you control: Put two +1/+1 counters on this creature. (That
//! spell won't resolve.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivmagusElemental
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[CostPart::exile(1, Zone::Stack, instant_or_sorcery())],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Nivmagus Elemental exiles its controller's bolt for two counters")
                .interaction(&[Card::LightningBolt])
                .battlefield(
                    P0,
                    &[
                        Card::NivmagusElemental,
                        Card::Mountain,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::LightningBolt, Prop::Instant])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets_player(THEM),
                    ME.casts(Prop::Instant),
                    ME.activates(Card::NivmagusElemental, 0),
                    ME.chooses(DecisionKind::ChooseObject, Card::LightningBolt),
                    Resolve,
                    ME.pt(Card::NivmagusElemental, 3, 4),
                    ME.has(Zone::Exile, Card::LightningBolt, 1),
                    THEM.life(20),
                ]),
        ];
}
