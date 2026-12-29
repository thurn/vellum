// Generated from the card store by `just card header`: notes go below the end marker.
//! The Muckslinger Gang {1}{B}{R}{G}
//! Legendary Creature — Goblin Lizard Beast, 3/3
//!
//! Each other creature you control gets +3/+3 as long as it's not attacking or blocking.
//! Creature spells you control and creature cards you own in any zone other than the battlefield or
//! the stack get +3/+3.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_IDLE_CREATURES: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::AnyOf(&[Filter::Attacking, Filter::Blocking])),
])));

const OFF_BATTLEFIELD_CREATURES: Objects = Objects::Everywhere(Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::InZone(Zone::Battlefield)),
]));

pub static CARD: CardDef = Printed::TheMuckslingerGang
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: OTHER_IDLE_CREATURES,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: OFF_BATTLEFIELD_CREATURES,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GANG: &str = Card::TheMuckslingerGang;
    const BEARS: &str = Card::GrizzlyBears;
    const ELVES: &str = Card::LlanowarElves;
    const HILL: &str = Card::HillGiant;
    const GORECLAW: &str = Card::GoreclawTerrorOfQalSisma;
    const FOREST: &str = Card::Forest;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Buffs other idle creatures on the battlefield, not itself or attackers")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[GANG, BEARS, MOUNTAIN])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.pt(GANG, 3, 3),
                ME.pt(BEARS, 5, 5),
                ME.passes(),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                // While attacking, Grizzly Bears loses the +3/+3 bonus and is 2/2.
                ME.pt(BEARS, 2, 2),
                ME.pt(GANG, 3, 3),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.pt(BEARS, 5, 5),
            ]),
        Scenario::new(
            "Buffs creature spells you control and creature cards you own off-battlefield",
        )
        .interaction(&[ELVES, HILL])
        .battlefield(P0, &[GANG, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .hand(P1, &[BEARS])
        .graveyard(P0, &[ELVES])
        .library(P0, &[HILL])
        .exile(P0, &[BEARS])
        .actions(&[
            ME.pt_in(Zone::Hand, BEARS, 5, 5),
            ME.pt_in(Zone::Graveyard, ELVES, 4, 4),
            ME.pt_in(Zone::Library, HILL, 6, 6),
            ME.pt_in(Zone::Exile, BEARS, 5, 5),
            THEM.pt_in(Zone::Hand, BEARS, 2, 2),
            ME.casts(BEARS),
            ME.pt_in(Zone::Stack, BEARS, 5, 5),
            Resolve,
            ME.pt(BEARS, 5, 5),
        ]),
        Scenario::new("Creature spell power bonus enables Goreclaw cost reduction")
            .interaction(&[HILL, GORECLAW])
            .battlefield(P0, &[GANG, GORECLAW, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[HILL])
            .actions(&[
                // Hill Giant is 3/3 ({3}{R}), becomes 6/6 on stack so Goreclaw discounts by {2}.
                ME.casts(HILL),
                Resolve,
                ME.pt(HILL, 6, 6),
            ]),
    ];
}
