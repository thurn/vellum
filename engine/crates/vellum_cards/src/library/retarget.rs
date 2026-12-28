//! Changing the target of a spell (CR 115.7a): Misdirection, cast for its alternative cost,
//! sends the opponent's Lightning Bolt at another legal target, and leaves a spell with no
//! other legal target as it is. Changing every target of a spell: Goblin Flectomancer moves one
//! whose later targets belong to its target player to the other player and what is theirs.

use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::prelude::{Action, ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone};

use crate::{names, props};

pub const MISDIRECTION: &str = names::MISDIRECTION;

const BOLT: &str = names::LIGHTNING_BOLT;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const OUST: &str = props::SORCERY.card;

/// P0 casts Misdirection by exiling the blue instant from their hand.
const PITCHED: Action = Action::Cast {
    player: P0,
    card: MISDIRECTION,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Misdirection sends Lightning Bolt at the opponent's creature")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SAMBAR])
        .hand(P0, &[MISDIRECTION, props::INSTANT.card])
        .battlefield(P1, &[names::MOUNTAIN, BEARS])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(SAMBAR),
            PITCHED,
            ME.has(Zone::Exile, props::INSTANT.card, 1),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(SAMBAR, 1),
            ME.has(Zone::Graveyard, MISDIRECTION, 1),
        ]),
    Scenario::new("Misdirection leaves a spell with no other legal target as it is")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SAMBAR])
        .hand(P0, &[MISDIRECTION, props::INSTANT.card])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[OUST])
        .actions(&[
            THEM.casts(OUST),
            PITCHED,
            ME.has(Zone::Library, SAMBAR, 1),
            ME.has(Zone::Graveyard, MISDIRECTION, 1),
        ]),
];

const FLECTOMANCER: &str = names::GOBLIN_FLECTOMANCER;

/// Each spell's later targets are the target player's, and nothing else of that player's could
/// take their places, so a target can change only because the player does.
pub const EVERY_TARGET: &[Scenario] = &[
    Scenario::new("Goblin Flectomancer moves Searing Blaze to the other player and their creature")
        .interaction(&[names::SEARING_BLAZE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[FLECTOMANCER, SAMBAR])
        .battlefield(P1, &[names::MOUNTAIN, BEARS])
        .hand(P1, &[names::SEARING_BLAZE, names::MOUNTAIN])
        .actions(&[
            // Landfall: Searing Blaze deals 3 damage, which kills the creature.
            THEM.plays(names::MOUNTAIN),
            THEM.casts(names::SEARING_BLAZE),
            THEM.targets_player(ME),
            THEM.targets(SAMBAR),
            ME.activates(FLECTOMANCER, 0),
            Resolve,
            ME.yes(),
            Resolve,
            ME.life(20),
            THEM.life(17),
            ME.controls(SAMBAR, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Goblin Flectomancer moves Krosan Reclamation to the other player's graveyard")
        .interaction(&[names::KROSAN_RECLAMATION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[FLECTOMANCER])
        .graveyard(P0, &[SAMBAR, BEARS])
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .graveyard(P1, &[OUST, props::INSTANT.card])
        .hand(P1, &[names::KROSAN_RECLAMATION])
        .actions(&[
            THEM.casts(names::KROSAN_RECLAMATION),
            THEM.targets_player(THEM),
            THEM.target_count(2),
            THEM.targets(OUST),
            ME.activates(FLECTOMANCER, 0),
            Resolve,
            ME.yes(),
            ME.targets(SAMBAR),
            // The sacrificed Goblin Flectomancer is there too, so this is a choice.
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, SAMBAR, 0),
            ME.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Graveyard, OUST, 1),
            THEM.has(Zone::Graveyard, props::INSTANT.card, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(MISDIRECTION, SCENARIOS), (FLECTOMANCER, EVERY_TARGET)];
