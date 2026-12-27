//! An Aura that enchants only what another Aura is attached to, Daybreak Coronet
//! ([`vellum_card::Filter::EnchantedByAnother`]): its own attachment never counts.

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const CORONET: &str = names::DAYBREAK_CORONET;
/// "Enchant creature. Enchanted creature gets +1/+2."
const STRENGTH: &str = names::HOLY_STRENGTH;
/// "Destroy target artifact or enchantment."
const DISENCHANT: &str = names::DISENCHANT;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const PLAINS: &str = names::PLAINS;

/// An Aura attached to an illegal object goes to the graveyard
/// ([CR 704.5m](https://yawgatog.com/resources/magic-rules/#R7045m)): "If an Aura is attached to an
/// illegal object or player, or is not attached to an object or player, that Aura is put into its
/// owner's graveyard."
const SCENARIOS: &[Scenario] = &[
    Scenario::new("Daybreak Coronet goes to the graveyard when the only other Aura leaves")
        .interaction(&[STRENGTH, DISENCHANT])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[ELK])
        .hand(P0, &[STRENGTH, CORONET, DISENCHANT])
        .actions(&[
            ME.casts(STRENGTH),
            ME.targets(BEARS),
            Resolve,
            // The other creature has no Aura, so there is one target and nothing to choose.
            ME.casts(CORONET),
            Resolve,
            ME.controls(CORONET, 1),
            ME.pt(BEARS, 6, 7),
            ME.casts(DISENCHANT),
            ME.targets(STRENGTH),
            Resolve,
            ME.controls(CORONET, 0),
            ME.has(Zone::Graveyard, CORONET, 1),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Two Daybreak Coronets are each the other's other Aura")
        .interaction(&[STRENGTH, DISENCHANT])
        .battlefield(
            P0,
            &[
                BEARS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[STRENGTH, CORONET, CORONET, DISENCHANT])
        .actions(&[
            ME.casts(STRENGTH),
            Resolve,
            ME.casts(CORONET),
            Resolve,
            ME.casts(CORONET),
            Resolve,
            ME.casts(DISENCHANT),
            ME.targets(STRENGTH),
            Resolve,
            ME.controls(CORONET, 2),
            ME.pt(BEARS, 8, 8),
        ]),
    Scenario::new("Daybreak Coronet does not resolve if the other Aura left in response")
        .interaction(&[STRENGTH, DISENCHANT])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P0, &[STRENGTH, CORONET])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(STRENGTH),
            Resolve,
            ME.casts(CORONET),
            THEM.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, CORONET, 1),
            ME.pt(BEARS, 2, 2),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[(CORONET, SCENARIOS)];
