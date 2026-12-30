// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Battle {3}{U}{U}
//! Enchantment
//!
//! Whenever a player chooses one or more targets, each player reveals the top card of their
//! library. The player who reveals the card with the greatest mana value may change the target or
//! targets. If two or more cards are tied for greatest, the target or targets remain unchanged.
//! Changing targets this way doesn't trigger abilities of permanents named Psychic Battle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicBattle
    .abilities(&[
        Ability::triggered(&Trigger::CHOOSES_TARGETS).effect(&Effect::OnStack(
            StackEffect::RetargetByGreatestReveal {
                of: Objects::TriggeredOn,
                silent: &Filter::Named(Card::PsychicBattle),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BATTLE: &str = Card::PsychicBattle;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Its controller reveals the greatest and moves the target")
            .battlefield(P0, &[BATTLE, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Prop::Flier, Card::Island])
            .library(P1, &[Prop::Vanilla, Card::Island])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.targets(Prop::Flier),
                stack(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 0),
            ]),
        Scenario::new("The opponent reveals the greatest and moves the target")
            .battlefield(P0, &[BATTLE, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Prop::Vanilla, Card::Island])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.targets(Prop::Flier),
                stack(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 0),
            ]),
        Scenario::new("Whoever reveals the greatest may leave the target")
            .battlefield(P0, &[BATTLE, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Prop::Flier, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.targets(Prop::Vanilla),
                stack(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
        Scenario::new("A tie for the greatest leaves the target")
            .battlefield(P0, &[BATTLE, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Prop::Vanilla, Card::Island])
            .library(P1, &[Prop::Instant, Card::Island])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
        Scenario::new("A third player reveals the greatest and moves the target")
            .seats(3)
            .battlefield(P0, &[BATTLE, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Prop::Vanilla, Card::Island])
            .library(P2, &[Prop::Flier, Card::Island])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                Player(P2).targets(Prop::Flier),
                stack(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 0),
            ]),
    ];
}
