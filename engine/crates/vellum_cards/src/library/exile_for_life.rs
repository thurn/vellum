//! Cards exiled from the library instead of life being paid
//! ([`vellum_card::Governed::PayLifeFromLibrary`]), and the cards put into exile this turn
//! ([`vellum_card::Tally::CardsPutIntoExile`]).

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ASHIOK: &str = names::ASHIOK_WICKED_MANIPULATOR;
const DEMON: &str = names::GRISELBRAND;
const NIGHTMARE: &str = "Nightmare Token";
const SPAWN: &str = "Eldrazi Spawn Token";
const CREATURE: &str = props::GREEN_CREATURE.card;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BOLT: &str = names::LIGHTNING_BOLT;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

/// "If you would pay life while your library has at least that many cards in it, exile that many
/// cards from the top of your library instead."
const PAYMENTS: &[Scenario] = &[
    Scenario::new("Seven cards of the library pay for Griselbrand at 7 life")
        .interaction(&[DEMON])
        .battlefield(P0, &[ASHIOK, DEMON])
        .life(P0, 7)
        .library(P0, &[ISLAND; 15])
        .actions(&[
            ME.activates(DEMON, 0),
            ME.has(Zone::Exile, ISLAND, 7),
            Resolve,
            ME.life(7),
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("A library of seven cards pays 7 life with all of them")
        .interaction(&[DEMON])
        .battlefield(P0, &[ASHIOK, DEMON])
        .library(P0, &[ISLAND; 7])
        .actions(&[
            ME.activates(DEMON, 0),
            ME.has(Zone::Exile, ISLAND, 7),
            ME.life(20),
        ]),
    Scenario::new("A library with too few cards leaves the life to pay")
        .interaction(&[DEMON])
        .battlefield(P0, &[ASHIOK, DEMON])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            ME.activates(DEMON, 0),
            ME.life(13),
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 6),
        ]),
    // "You can't pay more life than you have", however many cards the library has.
    Scenario::new("A player at 6 life can't pay 7, whatever their library holds")
        .interaction(&[DEMON])
        .battlefield(P0, &[ASHIOK, DEMON])
        .life(P0, 6)
        .library(P0, &[ISLAND; 15])
        .actions(&[ME.can_activate(DEMON, false)]),
    Scenario::new("A fetch land's 1 life is paid with the top card of the library")
        .interaction(&[names::FLOODED_STRAND])
        .battlefield(P0, &[ASHIOK, names::FLOODED_STRAND])
        .library(P0, &[SWAMP, ISLAND, SWAMP])
        .actions(&[
            ME.activates(names::FLOODED_STRAND, 0),
            ME.life(20),
            ME.has(Zone::Exile, SWAMP, 1),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.controls(ISLAND, 1),
        ]),
    Scenario::new("A shock land enters untapped for two cards of the library")
        .interaction(&[names::WATERY_GRAVE])
        .battlefield(P0, &[ASHIOK])
        .hand(P0, &[names::WATERY_GRAVE])
        .library(P0, &[SWAMP, SWAMP, ISLAND])
        .actions(&[
            ME.plays(names::WATERY_GRAVE),
            ME.yes(),
            ME.life(20),
            ME.has(Zone::Exile, SWAMP, 2),
            ME.tapped(names::WATERY_GRAVE, 0),
        ]),
    Scenario::new("Phyrexian mana is paid with two cards of the library")
        .interaction(&[names::GUT_SHOT])
        .battlefield(P0, &[ASHIOK])
        .hand(P0, &[names::GUT_SHOT])
        .library(P0, &[SWAMP, SWAMP, ISLAND])
        .actions(&[
            ME.casts(names::GUT_SHOT),
            ME.targets_player(THEM),
            ME.life(20),
            ME.has(Zone::Exile, SWAMP, 2),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("An alternative cost's 1 life is paid with a card of the library")
        .interaction(&[names::FORCE_OF_WILL, BOLT])
        .battlefield(P0, &[ASHIOK])
        .hand(P0, &[names::FORCE_OF_WILL, names::COUNTERSPELL])
        .library(P0, &[SWAMP, ISLAND])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Action::Cast {
                player: P0,
                card: names::FORCE_OF_WILL,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.life(20),
            ME.has(Zone::Exile, SWAMP, 1),
            ME.has(Zone::Exile, names::COUNTERSPELL, 1),
        ]),
    Scenario::new("A mana ability's 1 life is paid with a card of the library")
        .battlefield(P0, &[ASHIOK, names::PHYREXIAN_LENS])
        .hand(P0, &[BOLT])
        .library(P0, &[SWAMP, ISLAND])
        .interaction(&[names::PHYREXIAN_LENS, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.life(20),
            ME.has(Zone::Exile, SWAMP, 1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Life a resolving ability asks for is paid with a card of the library")
        .interaction(&[names::CARNOPHAGE])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[ASHIOK, names::CARNOPHAGE])
        .library(P0, &[SWAMP, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.life(20),
            ME.has(Zone::Exile, SWAMP, 1),
            ME.tapped(names::CARNOPHAGE, 0),
        ]),
    Scenario::new("Any amount of life may be paid with as many cards of the library")
        .interaction(&[names::NECRODOMINANCE])
        .battlefield(P0, &[ASHIOK, names::NECRODOMINANCE])
        .library(P0, &[SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
            ME.life(20),
            ME.has(Zone::Exile, SWAMP, 3),
            ME.has(Zone::Hand, ISLAND, 3),
        ]),
    // No life is lost, so Exquisite Blood sees none.
    Scenario::new("Life paid with the library is not lost")
        .interaction(&[DEMON, names::EXQUISITE_BLOOD])
        .battlefield(P0, &[ASHIOK, DEMON])
        .library(P0, &[ISLAND; 15])
        .battlefield(P1, &[names::EXQUISITE_BLOOD])
        .actions(&[ME.activates(DEMON, 0), stack(1), THEM.life(20)]),
    Scenario::new("An opponent of Ashiok's controller pays life as ever")
        .interaction(&[DEMON])
        .battlefield(P0, &[ASHIOK])
        .battlefield(P1, &[DEMON])
        .library(P1, &[ISLAND; 15])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.activates(DEMON, 0),
            THEM.life(13),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Damage takes life, which is no payment")
        .interaction(&[BOLT])
        .battlefield(P0, &[ASHIOK, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(17),
            ME.has_cards(Zone::Library, 5),
        ]),
];

/// Ashiok's −2, which creates two Nightmares.
const NIGHTMARES: Action = ME.activates(ASHIOK, 2);
/// The beginning of combat of the first turn.
const COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

/// "At the beginning of combat on your turn, if a card was put into exile this turn, put a +1/+1
/// counter on this token."
const EXILED_THIS_TURN: &[Scenario] = &[
    Scenario::new("With no card exiled the Nightmares get no counter")
        .battlefield(P0, &[ASHIOK])
        .actions(&[
            NIGHTMARES,
            Resolve,
            ME.controls(NIGHTMARE, 2),
            COMBAT,
            stack(0),
            ME.token_pt(NIGHTMARE, 1, 1),
        ]),
    Scenario::new("A card exiled before the Nightmares came gives each a counter")
        .interaction(&[SWORDS])
        .battlefield(P0, &[ASHIOK, names::PLAINS])
        .hand(P0, &[SWORDS])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(SWORDS),
            Resolve,
            NIGHTMARES,
            Resolve,
            COMBAT,
            stack(2),
            Resolve,
            Resolve,
            ME.token_pt(NIGHTMARE, 2, 2),
            ME.counters(NIGHTMARE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("A card exiled to pay life counts")
        .interaction(&[names::FLOODED_STRAND])
        .battlefield(P0, &[ASHIOK, names::FLOODED_STRAND])
        .library(P0, &[SWAMP, SWAMP])
        .actions(&[
            NIGHTMARES,
            Resolve,
            ME.activates(names::FLOODED_STRAND, 0),
            Resolve,
            COMBAT,
            stack(2),
        ]),
    Scenario::new("A token exiled is no card")
        .interaction(&[SWORDS])
        .battlefield(P0, &[ASHIOK, names::PLAINS])
        .hand(P0, &[SWORDS])
        .actions(&[
            NIGHTMARES,
            Resolve,
            ME.casts(SWORDS),
            Resolve,
            ME.controls(NIGHTMARE, 1),
            COMBAT,
            stack(0),
        ]),
    // Gemrazer's card is under the token, and goes to exile with it.
    Scenario::new("A card merged under an exiled token counts")
        .interaction(&[SWORDS, names::GEMRAZER, names::NEST_INVADER])
        .battlefield(P0, &[ASHIOK, names::FOREST, names::FOREST, names::FOREST])
        .permanents(P0, &[Permanent::token(SPAWN)])
        .hand(P0, &[names::GEMRAZER, names::NEST_INVADER])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            NIGHTMARES,
            Resolve,
            Action::Cast {
                player: P0,
                card: names::GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(SPAWN),
            Resolve,
            ME.no(),
            THEM.casts(SWORDS),
            THEM.targets(SPAWN),
            ME.has(Zone::Exile, names::GEMRAZER, 1),
            COMBAT,
            stack(2),
        ]),
    Scenario::new("An Adventure that resolves is put into exile")
        .interaction(&[names::GINGERBREAD_HUNTER])
        .battlefield(P0, &[ASHIOK, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::GINGERBREAD_HUNTER])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            NIGHTMARES,
            Resolve,
            ME.casts_face(names::GINGERBREAD_HUNTER, FaceIx::BACK),
            ME.targets(CREATURE),
            Resolve,
            ME.has(Zone::Exile, names::GINGERBREAD_HUNTER, 1),
            COMBAT,
            stack(2),
        ]),
    Scenario::new("A spell exiled in place of the graveyard counts")
        .interaction(&[BOLT, names::REST_IN_PEACE])
        .battlefield(P0, &[ASHIOK, names::REST_IN_PEACE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            NIGHTMARES,
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            COMBAT,
            stack(2),
        ]),
    Scenario::new("A card exiled last turn is not one of this turn's")
        .interaction(&[SWORDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ASHIOK])
        .battlefield(P1, &[names::PLAINS, CREATURE])
        .hand(P1, &[SWORDS])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            THEM.casts(SWORDS),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            NIGHTMARES,
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            stack(0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(ASHIOK, PAYMENTS), (ASHIOK, EXILED_THIS_TURN)];
