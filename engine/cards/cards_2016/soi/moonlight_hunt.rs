// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlight Hunt {1}{G}
//! Instant
//!
//! Choose target creature you don't control. Each creature you control that's a Wolf or a Werewolf
//! deals damage equal to its power to that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature you control that's a Wolf or a Werewolf."
const PACK: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Wolf),
        Filter::Subtype(Subtype::Werewolf),
    ]),
]));

pub static CARD: CardDef = Printed::MoonlightHunt
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&yours()),
        ]))])
        .effect(&damage_from(
            PACK,
            &Recipients::Permanents(target()),
            Amount::Power(PACK),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HUNT: &str = Card::MoonlightHunt;
    /// A 2/2 changeling is a Wolf and a Werewolf.
    const BOTH: &str = Card::WoodlandChangeling;
    /// A 3/3 Werewolf.
    const PACIFIST: &str = Card::LambholtPacifist;
    const DREADMAW: &str = Card::ColossalDreadmaw;
    const GIANT: &str = Card::HillGiant;
    const COLLAR: &str = Card::BasiliskCollar;
    const UNSUMMON: &str = Card::Unsummon;
    const AGGRESSION: &str = Card::ActOfAggression;
    const DEPRIVATION: &str = Card::SensoryDeprivation;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // Dealt twice over, the changeling's damage would be 4 and lifelink would gain 4.
        Scenario::new("Moonlight Hunt: a Wolf Werewolf deals once, with lifelink and deathtouch")
            .interaction(&[COLLAR])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, COLLAR, BOTH])
            .battlefield(P1, &[DREADMAW])
            .hand(P0, &[HUNT])
            .actions(&[
                ME.activates(COLLAR, 1),
                Resolve,
                ME.casts(HUNT),
                Resolve,
                ME.life(22),
                THEM.has(Zone::Graveyard, DREADMAW, 1),
            ]),
        Scenario::new("Moonlight Hunt: each Wolf and Werewolf you control adds its power")
            .interaction(&[PACIFIST])
            .battlefield(P0, &[FOREST, FOREST, BOTH, PACIFIST])
            .battlefield(P1, &[GIANT, PACIFIST])
            .hand(P0, &[HUNT])
            .actions(&[
                ME.casts(HUNT),
                ME.targets(GIANT),
                Resolve,
                THEM.has(Zone::Graveyard, GIANT, 1),
                ME.controls(BOTH, 1),
                ME.controls(PACIFIST, 1),
                THEM.controls(PACIFIST, 1),
            ]),
        Scenario::new("Moonlight Hunt: a Werewolf that leaves deals nothing and the rest still do")
            .interaction(&[UNSUMMON, PACIFIST])
            .battlefield(P0, &[FOREST, FOREST, BOTH, PACIFIST])
            .battlefield(P1, &[GIANT, ISLAND])
            .hand(P0, &[HUNT])
            .hand(P1, &[UNSUMMON])
            .actions(&[
                ME.casts(HUNT),
                THEM.casts(UNSUMMON),
                THEM.targets(PACIFIST),
                Resolve,
                THEM.controls(GIANT, 1),
            ]),
        Scenario::new("Moonlight Hunt does nothing once you control its target")
            .interaction(&[AGGRESSION, PACIFIST])
            // Two lands for the Hunt and three for Act of Aggression, whose {R/P} is paid with life.
            .battlefield(
                P0,
                &[FOREST, FOREST, FOREST, FOREST, FOREST, BOTH, PACIFIST],
            )
            .battlefield(P1, &[GIANT])
            .hand(P0, &[HUNT, AGGRESSION])
            .actions(&[
                ME.casts(HUNT),
                ME.casts(AGGRESSION),
                stack(2),
                Resolve,
                ME.controls(GIANT, 1),
                Resolve,
                ME.controls(GIANT, 1),
            ]),
        // -3/-0 leaves the changeling with negative power, so it deals no damage.
        Scenario::new("Moonlight Hunt: a Wolf without power deals no damage")
            .interaction(&[DEPRIVATION])
            .battlefield(P0, &[FOREST, FOREST, ISLAND, BOTH])
            .battlefield(P1, &[GIANT])
            .hand(P0, &[DEPRIVATION, HUNT])
            .actions(&[
                ME.casts(DEPRIVATION),
                ME.targets(BOTH),
                Resolve,
                ME.casts(HUNT),
                Resolve,
                THEM.controls(GIANT, 1),
            ]),
    ];
}
