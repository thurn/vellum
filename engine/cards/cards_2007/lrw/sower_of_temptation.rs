// Generated from the card store by `just card header`: notes go below the end marker.
//! Sower of Temptation {2}{U}{U}
//! Creature — Faerie Wizard, 2/2
//!
//! Flying
//! When this creature enters, gain control of target creature for as long as this creature remains
//! on the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SowerOfTemptation
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::REMAINS),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOWER: &str = Card::SowerOfTemptation;

    pub const SCENARIOS: &[Scenario] = &[
        // Control lasts while Sower stays: once the opponent bounces it, the creature goes
        // back to them.
        Scenario::new("Sower of Temptation's creature returns when Sower leaves")
            .hand(P0, &[SOWER])
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(SOWER),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(Prop::Vanilla, 1),
                THEM.casts(Prop::Removal),
                THEM.targets(SOWER),
                Resolve,
                ME.has(Zone::Hand, SOWER, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Sower of Temptation dies and the creature returns to its owner")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[SOWER])
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(P1, &[Prop::Vanilla, Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(SOWER),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::LightningBolt),
                THEM.targets(SOWER),
                Resolve,
                ME.has(Zone::Graveyard, SOWER, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // If Sower leaves before its ability resolves, the duration never starts and the
        // ability does nothing (see CR 611.2b).
        Scenario::new("Sower of Temptation bounced in response steals nothing")
            .hand(P0, &[SOWER])
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(SOWER),
                Resolve,
                ME.targets(Prop::Vanilla),
                // Sower is the only permanent of an opponent's that Removal can target.
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, SOWER, 1),
                // Neither player can act, so Sower's ability resolves at once, doing nothing.
                stack(0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
