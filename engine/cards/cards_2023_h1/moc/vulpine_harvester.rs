// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulpine Harvester {3}{W}
//! Creature — Phyrexian Fox, 3/3
//!
//! Whenever one or more Phyrexians you control attack, return target artifact card from your
//! graveyard to the battlefield if its mana value is less than or equal to their total power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulpineHarvester
    .abilities(&[Ability::triggered(
        &const {
            Trigger::attack_with(
                Players::You,
                Filter::Subtype(Subtype::Phyrexian),
                Declared::ANY,
            )
        },
    )
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ])))
    // The total power is read as the ability resolves, never as the target is chosen.
    .effect(&if_then(
        Condition::Compare(
            Amount::ManaValue(target()),
            Comparison::AtMost,
            Amount::Power(Objects::Carried),
        ),
        &return_to_battlefield(target()),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARVESTER: &str = Card::VulpineHarvester;
    /// A Phyrexian that is a 2/2.
    const RAGER: &str = Card::PhyrexianRager;
    /// A 2/2 that is no Phyrexian.
    const BEAR: &str = Prop::GreenCreature;
    /// Artifacts of mana value 5 and 6.
    const FIVE: &str = Card::GildedLotus;
    const SIX: &str = Card::WurmcoilEngine;
    const UNSUMMON: &str = Card::Unsummon;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // 3 + 2 is 5, which the Rager still counts toward once it has left (see CR 608.2h).
        Scenario::new("A Phyrexian that left counts with the power it last had")
            .interaction(&[RAGER, FIVE, UNSUMMON])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[HARVESTER, RAGER])
            .graveyard(P0, &[FIVE])
            .battlefield(P1, &[ISLAND])
            .hand(P1, &[UNSUMMON])
            .actions(&[
                THEM.passes(),
                ME.attacks_with(HARVESTER),
                ME.attacks_with(RAGER),
                stack(1),
                THEM.casts(UNSUMMON),
                THEM.targets(RAGER),
                Resolve,
                ME.has(Zone::Hand, RAGER, 1),
                ME.controls(FIVE, 1),
            ]),
        Scenario::new("Only the Phyrexians count, and a costlier artifact stays")
            .interaction(&[RAGER, SIX])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[HARVESTER, RAGER, BEAR])
            .graveyard(P0, &[SIX])
            .actions(&[
                ME.attacks_with(HARVESTER),
                ME.attacks_with(RAGER),
                ME.attacks_with(BEAR),
                stack(1),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, SIX, 1),
            ]),
    ];
}
