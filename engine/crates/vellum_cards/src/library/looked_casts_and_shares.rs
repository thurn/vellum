//! Looks at the top of a library that offer a free spell ([`vellum_card::Taken::MayCastFree`],
//! [`vellum_card::Taken::RevealMayCastBelowOrHand`]) or exile creatures for two players to share
//! ([`vellum_card::Taken::ExileThenShare`]).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Player, Resolve, THEM, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const MARVEL: &str = names::AETHERWORKS_MARVEL;
const CHALLENGE: &str = names::DUBIOUS_CHALLENGE;
const RASHMI: &str = names::RASHMI_ETERNITIES_CRAFTER;
/// Mana value 2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// Mana value 2.
const SAMBAR: &str = props::VANILLA.card;
/// Mana value 3.
const FLIER: &str = props::FLIER.card;
/// Mana value 3, with flash.
const BLADE: &str = props::FLASH_CREATURE.card;
const COUNTERSPELL: &str = props::INSTANT.card;
/// Mana value 0.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BLAZE: &str = names::BLAZE;
const SPLINTERS: &str = names::BONE_SPLINTERS;
const CLEANSING: &str = names::PLANAR_CLEANSING;
const CALM: &str = names::BLOSSOMING_CALM;
const GIANT: &str = names::BONECRUSHER_GIANT;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// The Marvel's second ability.
const LOOK: u8 = 1;

const SIX_ENERGY: Scenario = Scenario::new("ready")
    .battlefield(P0, &[MARVEL])
    .player_counters(
        P0,
        &[Counters {
            kind: CounterKind::Energy,
            count: 6,
        }],
    );

const MARVELS: &[Scenario] = &[
    SIX_ENERGY
        .titled("Aetherworks Marvel casts the sixth card free and bottoms the rest")
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FLIER, FOREST])
        .actions(&[
            ME.activates(MARVEL, LOOK),
            ME.player_counters(CounterKind::Energy, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, FLIER),
            Resolve,
            ME.controls(FLIER, 1),
            ME.has_cards(Zone::Library, 6),
            ME.library_top(&[FOREST]),
        ]),
    SIX_ENERGY
        .titled("Aetherworks Marvel bottoms a spell its controller declines")
        .library(P0, &[FLIER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
        .actions(&[
            ME.activates(MARVEL, LOOK),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            ME.has_cards(Zone::Library, 7),
            ME.library_top(&[FOREST]),
        ]),
    SIX_ENERGY
        .titled("Aetherworks Marvel offers nothing among six lands")
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FLIER])
        .actions(&[
            ME.activates(MARVEL, LOOK),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Library, 7),
            ME.library_top(&[FLIER]),
        ]),
    // See CR 107.3b: "the only legal choice for X is 0".
    SIX_ENERGY
        .titled("a spell with X cast by Aetherworks Marvel has an X of 0")
        .interaction(&[BLAZE])
        .library(P0, &[BLAZE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(MARVEL, LOOK),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BLAZE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(20),
            ME.has(Zone::Graveyard, BLAZE, 1),
        ]),
    // See CR 118.8: an additional cost is paid though the mana cost is not.
    SIX_ENERGY
        .titled("a spell cast by Aetherworks Marvel still costs its sacrifice")
        .interaction(&[SPLINTERS])
        .battlefield(P0, &[MARVEL, SAMBAR])
        .battlefield(P1, &[BEARS])
        .library(P0, &[SPLINTERS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(MARVEL, LOOK),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SPLINTERS),
            ME.targets(BEARS),
            ME.has(Zone::Graveyard, SAMBAR, 1),
            // The sacrificed creature was a permanent put into a graveyard.
            Resolve,
            ME.player_counters(CounterKind::Energy, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    SIX_ENERGY
        .titled("Aetherworks Marvel offers no spell whose sacrifice cannot be paid")
        .interaction(&[SPLINTERS])
        .battlefield(P1, &[BEARS])
        .library(P0, &[SPLINTERS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(MARVEL, LOOK),
            Resolve,
            stack(0),
            THEM.controls(BEARS, 1),
            ME.has_cards(Zone::Library, 6),
        ]),
    Scenario::new("Aetherworks Marvel counts itself among permanents destroyed together")
        .interaction(&[CLEANSING])
        .battlefield(
            P0,
            &[
                MARVEL, SAMBAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[CLEANSING])
        .actions(&[
            ME.casts(CLEANSING),
            Resolve,
            // One trigger for each of the two permanents.
            ME.chooses(DecisionKind::TriggerOrder, MARVEL),
            stack(2),
            Resolve,
            Resolve,
            ME.player_counters(CounterKind::Energy, 2),
            THEM.player_counters(CounterKind::Energy, 0),
        ]),
];

const CASTS_CHALLENGE: Scenario = Scenario::new("ready")
    .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
    .hand(P0, &[CHALLENGE])
    .library(
        P0,
        &[
            BEARS, FLIER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
        ],
    );

const CHALLENGES: &[Scenario] = &[
    CASTS_CHALLENGE
        .titled("the opponent takes one creature Dubious Challenge exiled and you get the other")
        .actions(&[
            ME.casts(CHALLENGE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(FLIER),
            ME.has(Zone::Exile, FLIER, 1),
            THEM.picks_up_to(FLIER),
            THEM.controls(FLIER, 1),
            ME.controls(FLIER, 0),
            ME.controls(BEARS, 1),
            ME.has_cards(Zone::Library, 8),
        ]),
    CASTS_CHALLENGE
        .titled("both creatures Dubious Challenge exiled are yours if the opponent takes none")
        .actions(&[
            ME.casts(CHALLENGE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(FLIER),
            THEM.done_picking(),
            ME.controls(FLIER, 1),
            ME.controls(BEARS, 1),
        ]),
    CASTS_CHALLENGE
        .titled("the opponent may take the only creature Dubious Challenge exiled")
        .actions(&[
            ME.casts(CHALLENGE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            THEM.picks_up_to(BEARS),
            THEM.controls(BEARS, 1),
            ME.controls(BEARS, 0),
            ME.has_cards(Zone::Library, 9),
        ]),
    CASTS_CHALLENGE
        .titled("the opponent is asked nothing if Dubious Challenge exiled no creature")
        .actions(&[
            ME.casts(CHALLENGE),
            Resolve,
            ME.done_picking(),
            stack(0),
            ME.has_cards(Zone::Library, 10),
            ME.has(Zone::Graveyard, CHALLENGE, 1),
        ]),
    // See CR 608.2b: "If all its targets, for every instance of the word “target,” are now
    // illegal, the spell or ability doesn’t resolve."
    CASTS_CHALLENGE
        .titled("Dubious Challenge exiles nothing once its opponent is an illegal target")
        .interaction(&[CALM])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[CALM])
        .actions(&[
            ME.casts(CHALLENGE),
            THEM.casts(CALM),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Library, 10),
            ME.has(Zone::Graveyard, CHALLENGE, 1),
        ]),
];

const THIRD_SEAT: &[Scenario] = &[POD
    .titled("only the opponent Dubious Challenge targets may take a creature")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
    .hand(P0, &[CHALLENGE])
    .library(P0, &[BEARS, FLIER, ISLAND])
    .actions(&[
        Player(P0).casts(CHALLENGE),
        Player(P0).targets_player(Player(P2)),
        Resolve,
        Player(P0).picks_up_to(BEARS),
        Player(P0).picks_up_to(FLIER),
        Player(P2).picks_up_to(BEARS),
        Player(P2).controls(BEARS, 1),
        Player(P0).controls(FLIER, 1),
        Player(P1).controls(BEARS, 0),
        Player(P1).controls(FLIER, 0),
    ])];

/// P0 can cast a creature of mana value 2 beside Rashmi.
const WITH_RASHMI: Scenario = Scenario::new("ready")
    .battlefield(P0, &[RASHMI, FOREST, FOREST, ISLAND, ISLAND])
    .hand(P0, &[BEARS, SAMBAR]);

const RASHMIS: &[Scenario] = &[
    WITH_RASHMI
        .titled("Rashmi casts a revealed spell of lesser mana value")
        .library(P0, &[THOPTER, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            Resolve,
            ME.controls(BEARS, 1),
            // The second spell of the turn reveals nothing.
            ME.casts(SAMBAR),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Library, 1),
        ]),
    WITH_RASHMI
        .titled("a spell Rashmi's controller declines goes to their hand")
        .library(P0, &[THOPTER, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Hand, THOPTER, 1),
            ME.controls(BEARS, 1),
        ]),
    WITH_RASHMI
        .titled("Rashmi offers no spell of equal mana value")
        .library(P0, &[SAMBAR, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.has(Zone::Hand, SAMBAR, 2),
            stack(1),
        ]),
    WITH_RASHMI
        .titled("Rashmi puts a revealed land into the hand")
        .library(P0, &[SWAMP, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
            stack(1),
        ]),
    // See CR 608.2h: "the effect uses the object's last known information."
    WITH_RASHMI
        .titled("Rashmi compares with a spell that was countered")
        .library(P0, &[THOPTER, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BEARS),
            THEM.casts(COUNTERSPELL),
            ME.chooses(DecisionKind::CastOffer, THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Rashmi reveals for the first spell of an opponent's turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[RASHMI, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BLADE])
        .library(P0, &[SAMBAR, ISLAND])
        .actions(&[
            ME.casts(BLADE),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SAMBAR),
            Resolve,
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.controls(BLADE, 1),
        ]),
    // The Giant's own mana value is 3 and its Adventure's is 2.
    Scenario::new("Rashmi offers only the face of lesser mana value")
        .interaction(&[GIANT])
        .battlefield(P0, &[RASHMI, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BLADE])
        .library(P0, &[GIANT, ISLAND])
        .actions(&[
            ME.casts(BLADE),
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, GIANT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MARVEL, MARVELS),
    (CHALLENGE, CHALLENGES),
    (CHALLENGE, THIRD_SEAT),
    (RASHMI, RASHMIS),
];
