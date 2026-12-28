//! Choices made as a spell or ability resolves, and permissions that last: a creature type chosen in
//! secret (A Killer Among Us), a search of several zones (Agency Outfitter), up to one permanent
//! for each player (Krenko's Buzzcrusher), cards their exiler may play until the end of their next
//! turn (Expedited Inheritance), additional land plays from a spell (Tail the Suspect), two
//! revealed piles (Intrude on the Mind) and numbers that all players reveal (Wheel of Misfortune).
//! See [CR 608.2d]: "If an effect of a spell or ability offers any choices other than choices
//! already made as part of casting the spell, activating the ability, or otherwise putting the
//! spell or ability on the stack, the player announces these while applying the effect."
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d

use vellum_card::{CounterKind, FaceIx, Purpose};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use super::piles::{takes_face_down, takes_face_up};
use crate::names;

const KILLER: &str = names::A_KILLER_AMONG_US;
const OUTFITTER: &str = names::AGENCY_OUTFITTER;
const GLASS: &str = names::MAGNIFYING_GLASS;
const CAP: &str = names::THINKING_CAP;
const BUZZCRUSHER: &str = names::KRENKOS_BUZZCRUSHER;
const INHERITANCE: &str = names::EXPEDITED_INHERITANCE;
const KELLAN: &str = names::KELLAN_INQUISITIVE_PRODIGY;
const INTRUDE: &str = names::INTRUDE_ON_THE_MIND;
const WHEEL: &str = names::WHEEL_OF_MISFORTUNE;
const HUMAN: &str = "Human Token";
const MERFOLK: &str = "Merfolk Token";
const THOPTER: &str = "Thopter Token";
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A card that is no permanent.
const SPELL: &str = crate::props::INSTANT.card;
/// A nonbasic land.
const TUNDRA: &str = names::TUNDRA;
/// A nonbasic land with indestructible.
const CITADEL: &str = names::DARKSTEEL_CITADEL;

/// `player` searches the graveyard and the hand, and the library too if `all`.
const fn searches(player: Player, all: bool) -> Action {
    let n = if all {
        Purpose::SEARCH_ALL
    } else {
        Purpose::SEARCH_HAND_GRAVEYARD
    };
    player.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
}

/// Casts A Killer Among Us, chooses `chosen` for it, and attacks with the Human two turns later.
const KILLS: Scenario = Scenario::new("killer")
    .battlefield(P0, &[names::FOREST; 5])
    .hand(P0, &[KILLER])
    .library(P0, &[names::FOREST; 4])
    .library(P1, &[names::ISLAND; 4]);

/// "Then secretly choose Human, Merfolk, or Goblin." "Sacrifice this enchantment, Reveal the
/// creature type you chose: If target attacking creature token is the chosen type, put three +1/+1
/// counters on it and it gains deathtouch until end of turn."
const SECRETS: &[Scenario] = &[
    KILLS
        .titled("A Killer Among Us strengthens an attacking token of the chosen type")
        .actions(&[
            ME.casts(KILLER),
            Resolve,
            Resolve,
            // Only the three types are offered.
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.chooses_named("Human"),
            ME.controls(HUMAN, 1),
            ME.controls(MERFOLK, 1),
            ME.controls("Goblin Token", 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HUMAN),
            ME.done_attacking(),
            // The Human is the only attacker, so it is the target.
            ME.activates(KILLER, 1),
            ME.controls(KILLER, 0),
            Resolve,
            ME.token_pt(HUMAN, 4, 4),
            ME.counters(HUMAN, CounterKind::PlusOne, 3),
        ]),
    KILLS
        .titled("A Killer Among Us does nothing for a token of another type")
        .actions(&[
            ME.casts(KILLER),
            Resolve,
            Resolve,
            ME.chooses_named("Goblin"),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HUMAN),
            ME.done_attacking(),
            // The Human is the only attacker, so it is the target.
            ME.activates(KILLER, 1),
            Resolve,
            ME.token_pt(HUMAN, 1, 1),
            ME.has(Zone::Graveyard, KILLER, 1),
        ]),
];

/// The second ability refers only to a choice made as a result of the first ([CR 607.2d]), and
/// only the player who chose can reveal it.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
const NOTHING_TO_REVEAL: &[Scenario] = &[KILLS
    .titled("Only the A Killer Among Us with a choice made for it can be activated")
    .battlefield(
        P0,
        &[
            KILLER,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .actions(&[
        ME.casts(KILLER),
        Resolve,
        Resolve,
        ME.chooses_named("Human"),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(HUMAN),
        ME.done_attacking(),
        // Passing, or the ability of the one that chose.
        ME.deciding(DecisionKind::Priority, 2),
        ME.activates(KILLER, 1),
        Resolve,
        ME.controls(KILLER, 1),
        ME.token_pt(HUMAN, 4, 4),
    ])];

const OUTFITTING: Scenario = Scenario::new("outfitting")
    .battlefield(P0, &[names::ISLAND; 6])
    .interaction(&[GLASS, CAP]);

/// "You may search your graveyard, hand and/or library for a card named Magnifying Glass and/or a
/// card named Thinking Cap and put them onto the battlefield. If you search your library this way,
/// shuffle." Fewer may be found ([CR 701.23b]): "that player isn’t required to find some or all of
/// those cards even if they’re present in that zone."
///
/// [CR 701.23b]: https://yawgatog.com/resources/magic-rules/#R70123b
const ZONES: &[Scenario] = &[
    OUTFITTING
        .titled("Agency Outfitter finds one card in the graveyard and one in the library")
        .hand(P0, &[OUTFITTER])
        .graveyard(P0, &[GLASS, GLASS])
        .library(P0, &[names::ISLAND, CAP, names::ISLAND])
        .actions(&[
            ME.casts(OUTFITTER),
            Resolve,
            Resolve,
            ME.yes(),
            searches(ME, true),
            ME.picks_up_to(GLASS),
            ME.picks_up_to(CAP),
            ME.controls(GLASS, 1),
            ME.controls(CAP, 1),
            ME.has(Zone::Graveyard, GLASS, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
    OUTFITTING
        .titled("Agency Outfitter searches the hand and graveyard and leaves the library alone")
        .hand(P0, &[OUTFITTER, CAP])
        .graveyard(P0, &[GLASS])
        .library(P0, &[names::ISLAND, CAP, names::PLAINS])
        .actions(&[
            ME.casts(OUTFITTER),
            Resolve,
            Resolve,
            ME.yes(),
            searches(ME, false),
            ME.picks_up_to(CAP),
            ME.done_picking(),
            ME.controls(CAP, 1),
            ME.controls(GLASS, 0),
            ME.library_top(&[names::ISLAND, CAP, names::PLAINS]),
        ]),
    OUTFITTING
        .titled("Agency Outfitter's controller may search nothing")
        .interaction(&[CAP])
        .hand(P0, &[OUTFITTER, CAP])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(OUTFITTER),
            Resolve,
            Resolve,
            ME.no(),
            ME.has(Zone::Hand, CAP, 1),
        ]),
];

const CRUSHING: Scenario = Scenario::new("crushing").hand(P0, &[BUZZCRUSHER]);

/// "For each player, destroy up to one nonbasic land that player controls. For each land destroyed
/// this way, its controller may search their library for a basic land card, put it onto the
/// battlefield tapped, then shuffle."
const FOR_EACH_PLAYER: &[Scenario] = &[
    CRUSHING
        .titled("Krenko's Buzzcrusher destroys a nonbasic land of each player")
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, TUNDRA],
        )
        .battlefield(P1, &[TUNDRA, names::ISLAND])
        .library(P0, &[names::PLAINS, BEARS])
        .library(P1, &[names::FOREST, BEARS])
        .actions(&[
            ME.casts(BUZZCRUSHER),
            Resolve,
            Resolve,
            ME.picks_up_to(TUNDRA),
            ME.picks_up_to(TUNDRA),
            ME.yes(),
            ME.picks_up_to(names::PLAINS),
            THEM.yes(),
            THEM.picks_up_to(names::FOREST),
            ME.controls(TUNDRA, 0),
            ME.tapped(names::PLAINS, 1),
            THEM.controls(TUNDRA, 0),
            THEM.controls(names::ISLAND, 1),
            THEM.controls(names::FOREST, 1),
        ]),
    CRUSHING
        .titled("Krenko's Buzzcrusher spares a land not chosen, and its controller finds nothing")
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, TUNDRA],
        )
        .battlefield(P1, &[TUNDRA])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::FOREST])
        .actions(&[
            ME.casts(BUZZCRUSHER),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.picks_up_to(TUNDRA),
            THEM.no(),
            ME.controls(TUNDRA, 1),
            ME.controls(names::PLAINS, 0),
            THEM.controls(TUNDRA, 0),
            THEM.controls(names::FOREST, 0),
        ]),
    CRUSHING
        .titled("An indestructible land Krenko's Buzzcrusher chose stays and earns no search")
        .interaction(&[CITADEL])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, TUNDRA],
        )
        .battlefield(P1, &[CITADEL])
        .library(P1, &[names::FOREST])
        .actions(&[
            ME.casts(BUZZCRUSHER),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.picks_up_to(CITADEL),
            THEM.controls(CITADEL, 1),
            THEM.controls(names::FOREST, 0),
        ]),
];

/// One player's search does not replace what was destroyed for the next.
const FOR_EACH_OF_THREE: &[Scenario] = &[POD
    .titled("Krenko's Buzzcrusher destroys a land of each of three players, who each search")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[BUZZCRUSHER])
    .battlefield(
        P0,
        &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, TUNDRA],
    )
    .battlefield(P1, &[TUNDRA])
    .battlefield(P2, &[TUNDRA])
    .library(P0, &[names::PLAINS, names::PLAINS])
    .library(P1, &[names::FOREST, names::FOREST])
    .library(P2, &[names::MOUNTAIN, names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(BUZZCRUSHER),
        Resolve,
        Resolve,
        Player(P0).picks_up_to(TUNDRA),
        Player(P0).picks_up_to(TUNDRA),
        Player(P0).picks_up_to(TUNDRA),
        Player(P0).yes(),
        Player(P0).picks_up_to(names::PLAINS),
        Player(P1).yes(),
        Player(P1).picks_up_to(names::FOREST),
        Player(P2).yes(),
        Player(P2).picks_up_to(names::MOUNTAIN),
        Player(P0).tapped(names::PLAINS, 1),
        Player(P1).controls(names::FOREST, 1),
        Player(P2).controls(names::MOUNTAIN, 1),
    ])];

/// "Whenever a creature is dealt damage, its controller may exile that many cards from the top of
/// their library. They may play those cards until the end of their next turn." The next turn of
/// the player who may play them ends the permission, whoever controls the enchantment.
const THEIR_NEXT_TURN: &[Scenario] = &[
    Scenario::new("The controller of a damaged creature plays a land in their next turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[INHERITANCE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[GIANT])
        .library(P0, &[names::MOUNTAIN; 3])
        .library(
            P1,
            &[
                names::FOREST,
                BEARS,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Exile, names::FOREST, 1),
            THEM.has_cards(Zone::Exile, 3),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.plays(names::FOREST),
            THEM.controls(names::FOREST, 1),
            // Two cards are left in exile, and the land play is used.
            THEM.has_cards(Zone::Exile, 2),
        ]),
    Scenario::new("The cards can no longer be played once their player's next turn has ended")
        .interaction(&[BOLT])
        .battlefield(P0, &[INHERITANCE, names::MOUNTAIN, GIANT])
        .hand(P0, &[BOLT])
        .library(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::ISLAND,
                BEARS,
                BEARS,
                BEARS,
            ],
        )
        .library(P1, &[BEARS; 5])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            Resolve,
            ME.yes(),
            // In the same turn, and in the next.
            ME.plays(names::PLAINS),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(names::SWAMP),
            advance_to(5, TurnStep::PrecombatMain),
            ME.has(Zone::Exile, names::ISLAND, 1),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    Scenario::new("Cards exiled during their player's own turn can be played in the turn after it")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[INHERITANCE])
        .battlefield(P1, &[GIANT, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(P0, &[BEARS; 3])
        .library(P1, &[names::FOREST, BEARS, BEARS, BEARS, BEARS])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(GIANT),
            Resolve,
            Resolve,
            THEM.yes(),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.plays(names::FOREST),
            THEM.controls(names::FOREST, 1),
        ]),
    Scenario::new("The controller of a damaged creature may exile nothing")
        .interaction(&[BOLT])
        .battlefield(P0, &[INHERITANCE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[GIANT])
        .library(P1, &[names::FOREST; 4])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            Resolve,
            THEM.no(),
            THEM.has_cards(Zone::Exile, 0),
        ]),
];

/// "You may play an additional land this turn." Two such effects add two plays ([CR 305.2a]): "If
/// the number of lands the player can play is greater, the play is legal."
///
/// [CR 305.2a]: https://yawgatog.com/resources/magic-rules/#R3052a
const LAND_PLAYS: &[Scenario] = &[
    Scenario::new("Two Tail the Suspects let their controller play three lands")
        .battlefield(
            P0,
            &[names::FOREST, names::FOREST, names::ISLAND, names::ISLAND],
        )
        .hand(
            P0,
            &[
                KELLAN,
                KELLAN,
                names::PLAINS,
                names::SWAMP,
                names::MOUNTAIN,
                TUNDRA,
            ],
        )
        .actions(&[
            ME.casts_face(KELLAN, FaceIx::BACK),
            Resolve,
            ME.casts_face(KELLAN, FaceIx::BACK),
            Resolve,
            ME.controls(crate::tokens::CLUE_TOKEN, 2),
            ME.plays(names::PLAINS),
            ME.plays(names::SWAMP),
            ME.plays(names::MOUNTAIN),
            ME.has(Zone::Hand, TUNDRA, 1),
            // Passing, the abilities of the lands and Clues aside: the Tundra can't be played.
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("The additional land play of Tail the Suspect ends with the turn")
        .battlefield(P0, &[names::FOREST, names::ISLAND])
        .hand(P0, &[KELLAN, names::PLAINS, names::PLAINS, names::PLAINS])
        .library(P0, &[BEARS; 3])
        .library(P1, &[BEARS; 3])
        .actions(&[
            ME.casts_face(KELLAN, FaceIx::BACK),
            Resolve,
            ME.plays(names::PLAINS),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(names::PLAINS),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
];

/// "Whenever Kellan attacks, destroy up to one target artifact. If you controlled that permanent,
/// draw a card.", also where the artifact is not destroyed.
const CONTROLLED: &[Scenario] = &[
    Scenario::new("Kellan draws a card for an indestructible artifact its controller kept")
        .interaction(&[CITADEL])
        .battlefield(P0, &[KELLAN, CITADEL])
        .library(P0, &[BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KELLAN),
            ME.target_count(1),
            Resolve,
            ME.controls(CITADEL, 1),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Kellan draws no card for an artifact another player controlled")
        .interaction(&[GLASS])
        .battlefield(P0, &[KELLAN])
        .battlefield(P1, &[GLASS])
        .library(P0, &[BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KELLAN),
            ME.target_count(1),
            Resolve,
            THEM.controls(GLASS, 0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const INTRUDING: Scenario = Scenario::new("intruding")
    .battlefield(P0, &[names::ISLAND; 5])
    .hand(P0, &[INTRUDE])
    .library(
        P0,
        &[
            BEARS,
            SPELL,
            names::PLAINS,
            GIANT,
            names::SWAMP,
            names::FOREST,
        ],
    );

/// "Reveal the top five cards of your library and separate them into two piles. An opponent chooses
/// one of those piles. Put that pile into your hand and the other into your graveyard. Create a
/// 0/0 colorless Thopter artifact creature token with flying, then put a +1/+1 counter on it for
/// each card put into your graveyard this way."
const REVEALED_PILES: &[Scenario] = &[
    INTRUDING
        .titled("Intrude on the Mind's Thopter gets a counter for each card of the other pile")
        .actions(&[
            ME.casts(INTRUDE),
            Resolve,
            ME.picks_up_to(SPELL),
            ME.picks_up_to(GIANT),
            ME.done_picking(),
            takes_face_down(THEM),
            ME.has(Zone::Hand, SPELL, 1),
            ME.has(Zone::Hand, GIANT, 1),
            ME.has_cards(Zone::Hand, 2),
            // Three cards and Intrude on the Mind.
            ME.has_cards(Zone::Graveyard, 4),
            ME.token_pt(THOPTER, 3, 3),
            ME.counters(THOPTER, CounterKind::PlusOne, 3),
            ME.library_top(&[names::FOREST]),
        ]),
    INTRUDING
        .titled("Intrude on the Mind's Thopter dies when the pile put into the graveyard is empty")
        .actions(&[
            ME.casts(INTRUDE),
            Resolve,
            ME.done_picking(),
            takes_face_up(THEM),
            ME.has_cards(Zone::Hand, 5),
            ME.controls(THOPTER, 0),
        ]),
    INTRUDING
        .titled("Intrude on the Mind's chosen pile can be the empty one")
        .actions(&[
            ME.casts(INTRUDE),
            Resolve,
            ME.done_picking(),
            takes_face_down(THEM),
            ME.has_cards(Zone::Hand, 0),
            ME.token_pt(THOPTER, 5, 5),
        ]),
];

/// Three players each choose a number, P0's Wheel first in turn order. The Wheel's own hand and
/// library cards differ, so a new hand is told from the old one.
const WHEEL_OF_THREE: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[names::MOUNTAIN; 3])
    .hand(P0, &[WHEEL, names::SWAMP])
    .hand(P1, &[names::SWAMP; 2])
    .hand(P2, &[names::SWAMP; 3])
    .library(P0, &[names::ISLAND; 8])
    .library(P1, &[names::ISLAND; 8])
    .library(P2, &[names::ISLAND; 8]);

/// "Each player secretly chooses a number 0 or greater, then all players reveal those numbers
/// simultaneously and determine the highest and lowest numbers revealed this way. Wheel of
/// Misfortune deals damage equal to the highest number to each player who chose that number. Each
/// player who didn't choose the lowest number discards their hand, then draws seven cards."
const NUMBERS_OF_THREE: &[Scenario] = &[
    WHEEL_OF_THREE
        .titled("Wheel of Misfortune damages both players tied for the highest of three numbers")
        .actions(&[
            Player(P0).casts(WHEEL),
            Resolve,
            Player(P0).chooses_number(4),
            Player(P1).chooses_number(7),
            Player(P2).chooses_number(7),
            Player(P0).life(40),
            Player(P1).life(33),
            Player(P2).life(33),
            Player(P0).has_cards(Zone::Hand, 1),
            Player(P1).has(Zone::Hand, names::ISLAND, 7),
            Player(P1).has(Zone::Graveyard, names::SWAMP, 2),
            Player(P2).has(Zone::Hand, names::ISLAND, 7),
            Player(P2).has(Zone::Graveyard, names::SWAMP, 3),
        ]),
    WHEEL_OF_THREE
        .titled("Wheel of Misfortune leaves both players tied for the lowest number their hands")
        .actions(&[
            Player(P0).casts(WHEEL),
            Resolve,
            Player(P0).chooses_number(5),
            Player(P1).chooses_number(0),
            Player(P2).chooses_number(0),
            Player(P0).life(35),
            Player(P1).life(40),
            Player(P2).life(40),
            Player(P0).has(Zone::Hand, names::ISLAND, 7),
            Player(P1).has(Zone::Hand, names::SWAMP, 2),
            Player(P2).has(Zone::Hand, names::SWAMP, 3),
        ]),
    WHEEL_OF_THREE
        .titled("Wheel of Misfortune gives the middle of three numbers a new hand and no damage")
        .actions(&[
            Player(P0).casts(WHEEL),
            Resolve,
            Player(P0).chooses_number(2),
            Player(P1).chooses_number(9),
            Player(P2).chooses_number(1),
            Player(P0).life(40),
            Player(P1).life(31),
            Player(P2).life(40),
            Player(P0).has(Zone::Hand, names::ISLAND, 7),
            Player(P1).has(Zone::Hand, names::ISLAND, 7),
            Player(P2).has(Zone::Hand, names::SWAMP, 3),
        ]),
];

/// The scenarios of each card, by its name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KILLER, SECRETS),
    (KILLER, NOTHING_TO_REVEAL),
    (OUTFITTER, ZONES),
    (BUZZCRUSHER, FOR_EACH_PLAYER),
    (BUZZCRUSHER, FOR_EACH_OF_THREE),
    (INHERITANCE, THEIR_NEXT_TURN),
    (KELLAN, LAND_PLAYS),
    (KELLAN, CONTROLLED),
    (INTRUDE, REVEALED_PILES),
    (WHEEL, NUMBERS_OF_THREE),
];
