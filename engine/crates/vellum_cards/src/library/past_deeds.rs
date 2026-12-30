//! What a card asks of permanents and players after the thing it asks about is over: the card types
//! among the permanents a player sacrificed this turn (`vellum_card`'s `Tally::SacrificedTypes`), the
//! players that a creature of one name dealt combat damage in any turn of the game
//! (`Tally::CombatVictimsByName`), the total power of attackers that have left since
//! (`Amount::Power` of `Objects::Carried`), and the Foods and Humans that entered this turn and are
//! gone.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props, tokens};

const KORVOLD: &str = names::KORVOLD_GLEEFUL_GLUTTON;
const GOLLUM: &str = names::GOLLUM_OBSESSED_STALKER;
const PONY: &str = names::MOTIVATED_PONY;
const WITCH_KING: &str = names::WITCH_KING_SKY_SCOURGE;
const EOWYN: &str = names::EOWYN_SHIELDMAIDEN;
const KNIGHT: &str = tokens::HUMAN_KNIGHT_TOKEN;
/// A 1/1 artifact creature token.
const SERVO: &str = tokens::SERVO_TOKEN;

/// "Sacrifice a creature: Scry 1."
const SEER: &str = names::VISCERA_SEER;
/// "Create two 1/1 colorless Servo artifact creature tokens."
const EXHIBITION: &str = names::SERVO_EXHIBITION;
/// {0}, an artifact creature.
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;
/// {W}, a 1/1 Human: "Whenever another creature enters, you gain 1 life."
const WARDEN: &str = names::SOUL_WARDEN;
/// {W}, a 2/1 Human.
const VANGUARD: &str = names::ELITE_VANGUARD;
/// {1}, an artifact creature that is a Food.
const GINGERBRUTE: &str = names::GINGERBRUTE;
/// A 1/3 Wraith.
const WRAITH: &str = names::DIRTWATER_WRAITH;
const BOLT: &str = names::LIGHTNING_BOLT;
const GROWTH: &str = names::GIANT_GROWTH;
const TREASON: &str = names::ACT_OF_TREASON;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const THIRD: Player = Player(P2);

const fn at(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The library's top card stays where the Seer's scry found it.
const KEEP: Action = ME.done_picking();

const SACRIFICED_TYPES: &[Scenario] = &[
    // {5}{B}{R}{G} less {2}: the three colors and three of the four Islands.
    Scenario::new("a sacrificed artifact creature token counts as two card types")
        .interaction(&[SEER, EXHIBITION])
        .battlefield(
            P0,
            &[
                SEER, PLAINS, PLAINS, SWAMP, MOUNTAIN, FOREST, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[EXHIBITION, KORVOLD])
        .actions(&[
            ME.casts(EXHIBITION),
            Resolve,
            ME.activates(SEER, 0),
            ME.picks(SERVO),
            Resolve,
            KEEP,
            ME.casts(KORVOLD),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.controls(KORVOLD, 1),
        ]),
    // Creature and artifact, whether one permanent or two had them.
    Scenario::new("a card type that two sacrificed permanents had counts once")
        .interaction(&[SEER])
        .battlefield(
            P0,
            &[
                SEER,
                ORNITHOPTER,
                BEARS,
                SWAMP,
                MOUNTAIN,
                FOREST,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[KORVOLD])
        .actions(&[
            ME.activates(SEER, 0),
            ME.picks(ORNITHOPTER),
            Resolve,
            KEEP,
            ME.activates(SEER, 0),
            ME.picks(BEARS),
            Resolve,
            KEEP,
            ME.casts(KORVOLD),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.controls(KORVOLD, 1),
        ]),
    // The opponent sacrificed an artifact creature, and Korvold still costs {8}.
    Scenario::new("what an opponent sacrificed takes nothing off the cost")
        .interaction(&[SEER])
        .battlefield(
            P0,
            &[
                SWAMP, MOUNTAIN, FOREST, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[KORVOLD])
        .battlefield(P1, &[SEER, ORNITHOPTER])
        .actions(&[
            ME.passes(),
            THEM.activates(SEER, 0),
            THEM.picks(ORNITHOPTER),
            Resolve,
            THEM.done_picking(),
            ME.casts(KORVOLD),
            ME.tapped(ISLAND, 5),
        ]),
    // Artifact, creature and land: an instant has no permanent type.
    Scenario::new("Korvold counts the permanent types in the graveyard as its trigger resolves")
        .battlefield(P0, &[KORVOLD])
        .graveyard(P0, &[ORNITHOPTER, BEARS, FOREST, props::INSTANT.card])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KORVOLD),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(16),
            stack(1),
            Resolve,
            ME.counters(KORVOLD, CounterKind::PlusOne, 3),
            ME.has_cards(Zone::Hand, 3),
        ]),
];

const COMBAT_VICTIMS: &[Scenario] = &[
    // Each Ornithopter that enters gains 1 life after the combat.
    Scenario::new("an opponent Gollum hit loses the life its controller gained this turn")
        .interaction(&[WARDEN])
        .battlefield(P0, &[GOLLUM, WARDEN])
        .hand(P0, &[ORNITHOPTER, ORNITHOPTER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOLLUM),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.casts(ORNITHOPTER),
            Resolve,
            Resolve,
            ME.casts(ORNITHOPTER),
            Resolve,
            Resolve,
            ME.life(22),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("an opponent no Gollum has hit loses nothing")
        .interaction(&[WARDEN])
        .battlefield(P0, &[GOLLUM, WARDEN])
        .hand(P0, &[ORNITHOPTER])
        .actions(&[
            ME.casts(ORNITHOPTER),
            Resolve,
            Resolve,
            ME.life(21),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(20),
        ]),
    // The second Gollum has dealt no damage itself.
    Scenario::new("a second Gollum remembers whom a sacrificed one hit")
        .interaction(&[WARDEN, SEER])
        .battlefield(P0, &[GOLLUM, WARDEN, SEER, SWAMP, SWAMP])
        .hand(P0, &[GOLLUM])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOLLUM),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.activates(SEER, 0),
            ME.picks(GOLLUM),
            ME.has(Zone::Graveyard, GOLLUM, 1),
            Resolve,
            KEEP,
            ME.casts(GOLLUM),
            Resolve,
            Resolve,
            ME.life(21),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(18),
        ]),
    // P0's own ability asks who was hit, whoever's Gollum did it.
    Scenario::new("a stolen Gollum's victim is remembered, and its owner is not one")
        .interaction(&[WARDEN, TREASON])
        .seats(3)
        .battlefield(P0, &[WARDEN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[TREASON, ORNITHOPTER])
        .battlefield(P1, &[GOLLUM])
        .actions(&[
            ME.casts(TREASON),
            ME.targets(GOLLUM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOLLUM),
            at(ME, THIRD),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THIRD.life(19),
            ME.casts(ORNITHOPTER),
            Resolve,
            Resolve,
            ME.life(21),
            advance_to(1, TurnStep::End),
            Resolve,
            THIRD.life(18),
            THEM.life(20),
        ]),
    // Combat damage of turn 1, asked about in turn 3.
    Scenario::new("Gollum's victim of an earlier turn still loses life")
        .interaction(&[WARDEN])
        .battlefield(P0, &[GOLLUM, WARDEN])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOLLUM),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.life(19),
            ME.casts(ORNITHOPTER),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            Resolve,
            THEM.life(18),
        ]),
];

const FOODS: &[Scenario] = &[
    Scenario::new("a Food that entered this turn and was sacrificed still untaps the attackers")
        .interaction(&[GINGERBRUTE, SEER])
        .battlefield(P0, &[PONY, BEARS, ORNITHOPTER, SEER, FOREST])
        .hand(P0, &[GINGERBRUTE])
        .actions(&[
            ME.casts(GINGERBRUTE),
            Resolve,
            ME.activates(SEER, 0),
            ME.picks(GINGERBRUTE),
            Resolve,
            KEEP,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PONY),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            ME.tapped(BEARS, 1),
            Resolve,
            ME.tapped(PONY, 0),
            ME.tapped(BEARS, 0),
            ME.pt(PONY, 6, 6),
            ME.pt(BEARS, 5, 5),
            ME.pt(ORNITHOPTER, 0, 2),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(PONY, 3, 3),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("a Food that was there before this turn doesn't untap the attackers")
        .interaction(&[GINGERBRUTE])
        .battlefield(P0, &[PONY, BEARS, GINGERBRUTE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PONY),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            Resolve,
            ME.tapped(PONY, 1),
            ME.tapped(BEARS, 1),
            ME.pt(PONY, 4, 4),
            ME.pt(BEARS, 3, 3),
        ]),
];

const TOTAL_POWER: &[Scenario] = &[
    // 5 and 1, without the 2 of the creature that is no Wraith.
    Scenario::new("the attacking Wraiths' total power is exiled, and one of the cards is played")
        .interaction(&[WRAITH])
        .battlefield(P0, &[WITCH_KING, WRAITH, BEARS])
        .library(P0, &[FOREST; 9])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WITCH_KING),
            ME.attacks_with(WRAITH),
            ME.attacks_with(BEARS),
            Resolve,
            ME.has_cards(Zone::Exile, 6),
            ME.has_cards(Zone::Library, 3),
            advance_to(1, TurnStep::PostcombatMain),
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
        ]),
    // 5, and the 1 it had when it was last on the battlefield (CR 608.2h).
    Scenario::new("an attacking Wraith that died in response keeps its power in the total")
        .interaction(&[WRAITH, BOLT])
        .battlefield(P0, &[WITCH_KING, WRAITH])
        .library(P0, &[FOREST; 9])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(WITCH_KING),
            ME.attacks_with(WRAITH),
            stack(1),
            THEM.casts(BOLT),
            THEM.targets(WRAITH),
            Resolve,
            ME.has(Zone::Graveyard, WRAITH, 1),
            // Nobody can respond any more, so the ability has resolved too.
            stack(0),
            ME.has_cards(Zone::Exile, 6),
        ]),
    // The one attacker has grown to 4 by the time the ability resolves. The Witch-king stays home.
    Scenario::new("the total power is read as the ability resolves")
        .interaction(&[WRAITH, GROWTH])
        .battlefield(P0, &[WITCH_KING, WRAITH, FOREST])
        .hand(P0, &[GROWTH])
        .library(P0, &[ISLAND; 9])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WRAITH),
            ME.done_attacking(),
            stack(1),
            ME.casts(GROWTH),
            ME.targets(WRAITH),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 4),
        ]),
    Scenario::new("an attack without a Wraith exiles nothing")
        .battlefield(P0, &[WITCH_KING, BEARS])
        .library(P0, &[ISLAND; 9])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(0),
            ME.has_cards(Zone::Exile, 0),
        ]),
];

const HUMANS: &[Scenario] = &[
    Scenario::new("a Human that entered this turn and was sacrificed still brings two Knights")
        .interaction(&[VANGUARD, SEER])
        .battlefield(P0, &[EOWYN, SEER, PLAINS])
        .hand(P0, &[VANGUARD])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(VANGUARD),
            Resolve,
            ME.activates(SEER, 0),
            ME.picks(VANGUARD),
            Resolve,
            KEEP,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.controls(KNIGHT, 2),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Éowyn herself is not another Human that entered")
        .battlefield(P0, &[ISLAND, MOUNTAIN, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[EOWYN])
        .actions(&[
            ME.casts(EOWYN),
            Resolve,
            ME.controls(EOWYN, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.controls(KNIGHT, 0),
        ]),
    Scenario::new("five Humans with the two Knights draw no card")
        .interaction(&[VANGUARD])
        .battlefield(P0, &[EOWYN, VANGUARD, PLAINS])
        .hand(P0, &[VANGUARD])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(VANGUARD),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.controls(KNIGHT, 2),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // Éowyn, three others and the two Knights, counted once the Knights are there.
    Scenario::new("the two Knights count among the six Humans that draw a card")
        .interaction(&[VANGUARD])
        .battlefield(P0, &[EOWYN, VANGUARD, VANGUARD, PLAINS])
        .hand(P0, &[VANGUARD])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(VANGUARD),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.controls(KNIGHT, 2),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KORVOLD, SACRIFICED_TYPES),
    (GOLLUM, COMBAT_VICTIMS),
    (PONY, FOODS),
    (WITCH_KING, TOTAL_POWER),
    (EOWYN, HUMANS),
];
