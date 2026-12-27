// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Contest {1}{B}{G}
//! Instant
//!
//! Choose target creature you control and target creature an opponent controls. Each of those
//! creatures deals damage equal to its toughness to the other.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimContest
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&mutual_damage(target(), nth_target(1), Stat::Toughness))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRIM: &str = Card::GrimContest;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Grim Contest deals toughness, with deathtouch")
            .interaction(&[GIANT, Card::TyphoidRats])
            .battlefield(
                P0,
                &[Card::Swamp, Card::Forest, Card::Swamp, Card::TyphoidRats],
            )
            .hand(P0, &[GRIM])
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.casts(GRIM),
                Resolve,
                ME.has(Zone::Graveyard, Card::TyphoidRats, 1),
                THEM.has(Zone::Graveyard, GIANT, 1),
            ]),
        Scenario::new("Grim Contest's damage from a lifelinker gains its toughness")
            .interaction(&[GIANT, Card::ChildOfNight])
            .battlefield(
                P0,
                &[Card::Swamp, Card::Forest, Card::Swamp, Card::ChildOfNight],
            )
            .hand(P0, &[GRIM])
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.casts(GRIM),
                Resolve,
                ME.life(21),
                ME.has(Zone::Graveyard, Card::ChildOfNight, 1),
                THEM.controls(GIANT, 1),
            ]),
        Scenario::new("A prevention shield saves one side of Grim Contest only")
            .interaction(&[GIANT, Card::FemerefHealer])
            .battlefield(P0, &[Card::Swamp, Card::Forest, Card::Swamp, Prop::Vanilla])
            .hand(P0, &[GRIM])
            .battlefield(P1, &[GIANT, Card::FemerefHealer])
            .actions(&[
                ME.casts(GRIM),
                ME.targets(GIANT),
                THEM.activates(Card::FemerefHealer, 0),
                THEM.targets(GIANT),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.controls(GIANT, 1),
            ]),
        Scenario::new("Grim Contest with their target gone deals no damage")
            .interaction(&[GIANT, Card::Unsummon])
            .battlefield(P0, &[Card::Swamp, Card::Forest, Card::Swamp, Prop::Vanilla])
            .hand(P0, &[GRIM])
            .battlefield(P1, &[GIANT, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.casts(GRIM),
                THEM.casts(Card::Unsummon),
                THEM.targets(GIANT),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.has(Zone::Hand, GIANT, 1),
            ]),
        Scenario::new("Grim Contest with your target gone deals no damage")
            .interaction(&[GIANT, Card::Unsummon])
            .battlefield(P0, &[Card::Swamp, Card::Forest, Card::Swamp, Prop::Vanilla])
            .hand(P0, &[GRIM])
            .battlefield(P1, &[GIANT, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.casts(GRIM),
                THEM.casts(Card::Unsummon),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.controls(GIANT, 1),
            ]),
    ];
}
