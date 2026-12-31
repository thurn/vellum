//! Costs and limits that a count sets: a Swamp for each black mana symbol (see [CR 601.2f]), an X that
//! the text of a spell defines (see [CR 107.3c]), and activations limited by the permanents a player
//! controls (see [CR 602.5b]).
//!
//! [CR 107.3c]: https://yawgatog.com/resources/magic-rules/#R1073c
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

/// "Spells cost an additional 'Sacrifice a Swamp' to cast for each black mana symbol in their mana
/// costs", and the same of activated abilities.
const DROUGHT: &str = names::DROUGHT;
/// {X}{B}: "X is the number of artifact and/or creature cards in an opponent's graveyard as you cast this
/// spell. Distribute X +1/+1 counters among any number of target creatures."
const SPOILS: &str = names::SPOILS_OF_WAR;
/// "{B}: This enchantment deals 1 damage to each creature and each player. Activate no more times each turn
/// than the number of snow Swamps you control."
const WISPS: &str = names::WITHERING_WISPS;
/// {B}: "Add {B}{B}{B}."
const RITUAL: &str = names::DARK_RITUAL;
/// "{B}: This creature gets +1/+1 until end of turn."
const SHADE: &str = names::NANTUKO_SHADE;
const CITADEL: &str = names::BOLASS_CITADEL;
const ELF: &str = names::BLOODBRAID_ELF;
const BEARS: &str = names::GRIZZLY_BEARS;
const SWAMP: &str = names::SWAMP;
const SNOW_SWAMP: &str = names::SNOW_COVERED_SWAMP;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

const NEXT_UPKEEP: Action = advance_to(2, TurnStep::Upkeep);

const COSTS_SWAMPS: &[Scenario] = &[
    Scenario::new("Drought takes the Swamp that paid for a black spell")
        .interaction(&[RITUAL])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[DROUGHT])
        .hand(P0, &[RITUAL])
        .actions(&[
            ME.casts(RITUAL),
            ME.controls(SWAMP, 0),
            ME.has(Zone::Graveyard, SWAMP, 1),
        ]),
    Scenario::new("Drought takes a Swamp for a black ability")
        .interaction(&[SHADE])
        .battlefield(P0, &[SHADE, SWAMP, DROUGHT])
        .actions(&[
            ME.activates(SHADE, 0),
            ME.controls(SWAMP, 0),
            Resolve,
            ME.pt(SHADE, 3, 2),
        ]),
    Scenario::new("Drought asks which two of three Swamps a black creature takes")
        .interaction(&[SHADE])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, DROUGHT])
        .hand(P0, &[SHADE])
        .actions(&[
            ME.casts(SHADE),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, SWAMP),
            ME.chooses(DecisionKind::ChooseObject, SWAMP),
            ME.controls(SWAMP, 1),
        ]),
    Scenario::new("Drought takes a Swamp for an opponent's black ability")
        .interaction(&[SHADE])
        .battlefield(P0, &[DROUGHT])
        .battlefield(P1, &[SHADE, SWAMP, SWAMP])
        .actions(&[
            THEM.activates(SHADE, 0),
            THEM.chooses(DecisionKind::ChooseObject, SWAMP),
            THEM.controls(SWAMP, 1),
            Resolve,
            THEM.pt(SHADE, 3, 2),
        ]),
];

const DEFINES_X: &[Scenario] = &[
    Scenario::new("Spoils of War distributes as many counters as the opponent's creature cards")
        .battlefield(P0, &[BEARS, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[BEARS, BEARS, SWAMP])
        .hand(P0, &[SPOILS])
        .actions(&[
            ME.casts(SPOILS),
            ME.target_count(1),
            ME.tapped(SWAMP, 3),
            Resolve,
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("Spoils of War cast with Bolas's Citadel costs life for its X too")
        .interaction(&[CITADEL])
        .battlefield(P0, &[CITADEL, BEARS])
        .graveyard(P1, &[BEARS, BEARS, BEARS])
        .library(P0, &[SPOILS, FOREST])
        .actions(&[
            Action::Cast {
                player: P0,
                card: SPOILS,
                face: FaceIx::FRONT,
                costs: Castings::FREE,
            },
            ME.target_count(1),
            ME.life(16),
            Resolve,
            ME.pt(BEARS, 5, 5),
        ]),
    // "The resulting spell's mana value is less than this spell's mana value" (see CR 702.85a).
    Scenario::new("cascade casts Spoils of War while its X keeps the mana value below")
        .interaction(&[ELF])
        .battlefield(P0, &[BEARS, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .graveyard(P1, &[BEARS, BEARS])
        .hand(P0, &[ELF])
        .library(P0, &[SPOILS, FOREST])
        .actions(&[
            ME.casts(ELF),
            Resolve,
            ME.chooses(vellum_engine::DecisionKind::CastOffer, SPOILS),
            ME.target_count(1),
            Resolve,
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("cascade doesn't cast Spoils of War whose X makes the mana value too great")
        .interaction(&[ELF])
        .battlefield(P0, &[BEARS, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .graveyard(P1, &[BEARS, BEARS, BEARS])
        .hand(P0, &[ELF])
        .library(P0, &[SPOILS, FOREST])
        .actions(&[
            ME.casts(ELF),
            Resolve,
            stack(1),
            ME.has_cards(Zone::Exile, 0),
            ME.library_top(&[FOREST, SPOILS]),
        ]),
];

const COUNTS_ACTIVATIONS: &[Scenario] = &[
    Scenario::new("Withering Wisps is activated once for each snow Swamp")
        .battlefield(P0, &[WISPS, SNOW_SWAMP, SNOW_SWAMP, SWAMP])
        .actions(&[
            ME.activates(WISPS, 1),
            Resolve,
            ME.can_activate(WISPS, true),
            ME.activates(WISPS, 1),
            ME.can_activate(WISPS, false),
            Resolve,
            THEM.life(18),
            ME.life(18),
        ]),
    Scenario::new("Withering Wisps leaves at the end step of a turn without creatures")
        .battlefield(P0, &[WISPS])
        .actions(&[NEXT_UPKEEP, ME.has(Zone::Graveyard, WISPS, 1)]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DROUGHT, COSTS_SWAMPS),
    (SPOILS, DEFINES_X),
    (WISPS, COUNTS_ACTIVATIONS),
];
