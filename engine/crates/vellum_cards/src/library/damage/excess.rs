//! Excess damage ([CR 120.10]): "If those sources together dealt an amount of damage to a creature
//! greater than lethal damage, excess damage equal to the difference was dealt to that creature."
//!
//! [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010

use vellum_engine::card::ManaColor;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const RINGS: &str = names::RAZOR_RINGS;
const KAI: &str = names::THE_LAST_AGNI_KAI;
/// A 2/2 with no abilities.
const BEARS: &str = props::GREEN_CREATURE.card;

/// Razor Rings' 4 damage to an attacking 2/2 is 2 more than lethal. After a Lightning Bolt marked
/// 3 damage on a 4/4, 1 is lethal, so 3 of the 4 are excess ([CR 120.4a]): "taking into account
/// damage already marked on the creature". A 4/4 with none marked is dealt no excess damage.
///
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
pub const GAINED_AS_LIFE: &[Scenario] = &[
    Scenario::new("Razor Rings gains life equal to the damage past lethal")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .hand(P0, &[RINGS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            ME.casts(RINGS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(22),
        ]),
    Scenario::new("Damage already marked on the creature makes more of it excess")
        .interaction(&[names::LIGHTNING_BOLT, names::AIR_ELEMENTAL])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::MOUNTAIN])
        .hand(P0, &[RINGS, names::LIGHTNING_BOLT])
        .battlefield(P1, &[names::AIR_ELEMENTAL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(names::AIR_ELEMENTAL),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(names::AIR_ELEMENTAL),
            Resolve,
            THEM.passes(),
            ME.casts(RINGS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, names::AIR_ELEMENTAL, 1),
            ME.life(23),
        ]),
    Scenario::new("Exactly lethal damage gains no life")
        .interaction(&[names::AIR_ELEMENTAL])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .hand(P0, &[RINGS])
        .battlefield(P1, &[names::AIR_ELEMENTAL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(names::AIR_ELEMENTAL),
            ME.casts(RINGS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, names::AIR_ELEMENTAL, 1),
            ME.life(20),
        ]),
];

/// The Last Agni Kai reads the excess damage of the creature the opponent controls alone: a 2/2
/// of yours that fights a 4/4 is dealt 2 excess damage, and adds no mana. From a source with
/// deathtouch, any damage past 1 is excess ([CR 120.4a]): "Any amount of damage greater than 1 is
/// excess damage if the source dealing that damage to a creature has deathtouch."
///
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
pub const ADDED_AS_MANA: &[Scenario] = &[
    Scenario::new("Excess damage to your own creature adds no mana")
        .interaction(&[names::AIR_ELEMENTAL])
        .battlefield(P0, &[BEARS, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[KAI])
        .battlefield(P1, &[names::AIR_ELEMENTAL])
        .actions(&[
            ME.casts(KAI),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.mana(ManaColor::Red, 0),
        ]),
    Scenario::new("A creature with deathtouch deals excess damage past 1")
        .interaction(&[names::AIR_ELEMENTAL, names::PIRATE_PEDDLERS])
        .battlefield(
            P0,
            &[names::PIRATE_PEDDLERS, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[KAI])
        .battlefield(P1, &[names::AIR_ELEMENTAL])
        .actions(&[
            ME.casts(KAI),
            Resolve,
            THEM.has(Zone::Graveyard, names::AIR_ELEMENTAL, 1),
            ME.mana(ManaColor::Red, 1),
        ]),
];
