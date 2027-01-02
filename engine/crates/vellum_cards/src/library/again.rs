//! What a creature entering, dying or attacking does for more than itself: abilities that
//! trigger an additional time ([CR 603.2d]), an Equipment whose text applies while the equipped
//! creature attacks, a permission to play a card during the turns a lore counter was put on its
//! Saga, and creatures exiled instead of dying, linked to what exiled them ([CR 607.2a]).
//!
//! [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CHOCOBO: &str = names::TRAVELING_CHOCOBO;
const MASAMUNE: &str = names::THE_MASAMUNE;
const CLOUD: &str = names::CLOUD_MIDGAR_MERCENARY;
const BRYNHILDR: &str = names::SUMMON_BRYNHILDR;
const CRYSTAL: &str = names::THE_DARKNESS_CRYSTAL;

const THRONE: &str = names::ROAMING_THRONE;

/// "When this creature dies, create a 1/1 white Spirit creature token with flying."
const TRAVELER: &str = names::DOOMED_TRAVELER;
const WARDEN: &str = names::SOUL_WARDEN;
const COURSER: &str = names::COURSER_OF_KRUPHIX;
const CROW: &str = names::STORM_CROW;
const CLAMP: &str = names::SKULLCLAMP;
const ARTIST: &str = names::BLOOD_ARTIST;
const SEPHIROTH: &str = names::SEPHIROTH_FABLED_SOLDIER;
const BOLT: &str = names::LIGHTNING_BOLT;
const PEACE: &str = names::REST_IN_PEACE;
const MURDER: &str = names::MURDER;
const BEARS: &str = names::GRIZZLY_BEARS;
const LIONS: &str = names::SAVANNAH_LIONS;
const GOBLIN: &str = names::RAGING_GOBLIN;
const ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// "If a land or Bird you control entering the battlefield causes a triggered ability of a
/// permanent you control to trigger, that ability triggers an additional time."
pub const A_LAND_OR_BIRD_ENTERING: &[Scenario] = &[
    Scenario::new("a Bird you control entering triggers an ability twice")
        .interaction(&[WARDEN, CROW])
        .battlefield(P0, &[CHOCOBO, WARDEN, ISLAND, ISLAND])
        .hand(P0, &[CROW])
        .actions(&[
            ME.casts(CROW),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.life(22),
        ]),
    Scenario::new("a land you control entering triggers an ability twice")
        .interaction(&[COURSER])
        .battlefield(P0, &[CHOCOBO, COURSER])
        .hand(P0, &[FOREST])
        .actions(&[ME.plays(FOREST), stack(2), Resolve, Resolve, ME.life(22)]),
    Scenario::new("a one or more ability that a Bird entering caused triggers twice")
        .interaction(&[names::VALLEY_QUESTCALLER, CROW])
        .battlefield(P0, &[CHOCOBO, names::VALLEY_QUESTCALLER, ISLAND, ISLAND])
        .hand(P0, &[CROW])
        .library(P0, &[FOREST, FOREST])
        .actions(&[ME.casts(CROW), Resolve, stack(2), Resolve]),
    Scenario::new("a creature that is no Bird triggers an ability once")
        .interaction(&[WARDEN])
        .battlefield(P0, &[CHOCOBO, WARDEN, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[ME.casts(BEARS), Resolve, stack(1), Resolve, ME.life(21)]),
    Scenario::new("an opponent's Bird entering triggers an ability once")
        .interaction(&[WARDEN, CROW])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CHOCOBO, WARDEN])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[CROW])
        .actions(&[THEM.casts(CROW), Resolve, stack(1), Resolve, ME.life(21)]),
];

/// "As long as Cloud is equipped, if a triggered ability of Cloud or an Equipment attached to it
/// triggers, that ability triggers an additional time."
pub const OF_ITSELF_OR_ITS_EQUIPMENT: &[Scenario] = &[
    // The ability that triggers as the equipped creature dies looks back to when it was
    // equipped.
    Scenario::new("an ability of the Equipment attached to it triggers twice as it dies")
        .interaction(&[CLAMP, BOLT])
        .battlefield(P0, &[CLOUD, CLAMP, PLAINS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(CLAMP, 2),
            Resolve,
            // Skullclamp gives -1 toughness, so Cloud, a 2/1, dies.
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, ISLAND, 4),
        ]),
    Scenario::new("unequipped, its own ability triggers once")
        .battlefield(P0, &[PLAINS, PLAINS, CLAMP])
        .hand(P0, &[CLOUD])
        .library(P0, &[CLAMP, CLAMP])
        .interaction(&[CLAMP])
        .actions(&[
            ME.casts(CLOUD),
            Resolve,
            stack(1),
            Resolve,
            ME.picks_up_to(CLAMP),
            ME.has(Zone::Hand, CLAMP, 1),
        ]),
    Scenario::new("another creature's Equipment triggers once")
        .interaction(&[CLAMP, LIONS])
        .battlefield(P0, &[CLOUD, LIONS, CLAMP, PLAINS])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(CLAMP, 2),
            ME.targets(LIONS),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
        ]),
];

const EQUIPPED: Scenario =
    Scenario::new("").battlefield(P0, &[MASAMUNE, ARTIST, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP]);

/// "Equipped creature has 'If a creature dying causes a triggered ability of this creature or an
/// emblem you own to trigger, that ability triggers an additional time.'"
pub const A_CREATURE_DYING: &[Scenario] = &[
    EQUIPPED
        .titled("a creature dying triggers the equipped creature's ability twice")
        .interaction(&[ARTIST, MURDER])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.activates(MASAMUNE, 3),
            Resolve,
            ME.casts(MURDER),
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
    // CR 603.10a: the equipped creature still had the ability just before it died.
    EQUIPPED
        .titled("the equipped creature's own dying triggers its ability twice")
        .interaction(&[ARTIST, MURDER])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.activates(MASAMUNE, 3),
            Resolve,
            ME.casts(MURDER),
            ME.targets(ARTIST),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(18),
        ]),
    // The fourth resolution of its ability this turn transforms Sephiroth, whose emblem has the
    // ability from then on.
    Scenario::new("a creature dying triggers the ability of your emblem twice")
        .interaction(&[SEPHIROTH, BOLT, names::HILL_GIANT])
        .battlefield(
            P0,
            &[
                MASAMUNE, SEPHIROTH, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, BOLT, BOLT])
        .battlefield(P1, &[BEARS, BEARS, names::HILL_GIANT])
        .actions(&[
            ME.activates(MASAMUNE, 3),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            THEM.life(18),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.casts(BOLT),
            ME.targets(names::HILL_GIANT),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.life(26),
        ]),
    Scenario::new("a creature that is not equipped triggers its ability once")
        .interaction(&[ARTIST, MURDER])
        .battlefield(P0, &[MASAMUNE, ARTIST, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("a non-dying trigger of the equipped creature triggers once")
        .interaction(&[WARDEN])
        .battlefield(P0, &[MASAMUNE, WARDEN, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(MASAMUNE, 3),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.life(21),
        ]),
];

/// "As long as equipped creature is attacking, it has first strike and must be blocked if able."
pub const WHILE_IT_ATTACKS: &[Scenario] = &[
    Scenario::new("an attacker with the Equipment must be blocked and strikes first")
        .interaction(&[GOBLIN, LIONS])
        .battlefield(P0, &[MASAMUNE, GOBLIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[LIONS])
        .actions(&[
            ME.activates(MASAMUNE, 3),
            Resolve,
            ME.passes(),
            // The one legal declaration has the Lions block, so nothing is asked.
            ME.attacks_with(GOBLIN),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(LIONS, 0),
            ME.controls(GOBLIN, 1),
            THEM.life(20),
        ]),
    Scenario::new("an attacker with the Equipment only forces one of two blockers")
        .interaction(&[GOBLIN, LIONS])
        .battlefield(P0, &[MASAMUNE, GOBLIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[LIONS, BEARS])
        .actions(&[
            ME.activates(MASAMUNE, 3),
            Resolve,
            ME.passes(),
            ME.attacks_with(GOBLIN),
            THEM.chooses(DecisionKind::Blocker, LIONS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(LIONS, 0),
            THEM.controls(BEARS, 1),
            ME.controls(GOBLIN, 1),
            THEM.life(20),
        ]),
    Scenario::new("a blocker with the Equipment has no first strike")
        .interaction(&[GOBLIN])
        .battlefield(P0, &[MASAMUNE, GOBLIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GOBLIN])
        .actions(&[
            ME.activates(MASAMUNE, 3),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            THEM.attacks_with(GOBLIN),
            ME.chooses(DecisionKind::Blocker, GOBLIN),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.controls(GOBLIN, 0),
            ME.controls(GOBLIN, 0),
        ]),
];

/// "Exile the top card of your library. During any turn you put a lore counter on this Saga, you
/// may play that card."
pub const DURING_A_LORE_TURN: &[Scenario] = &[
    Scenario::new("the card is played the turn its Saga enters, a land among them")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BRYNHILDR])
        .library(P0, &[ISLAND, FOREST, FOREST])
        .actions(&[
            ME.casts(BRYNHILDR),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, ISLAND, 1),
            ME.plays(ISLAND),
            ME.controls(ISLAND, 1),
        ]),
    Scenario::new("the card is played on a later turn with another lore counter")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BRYNHILDR])
        .library(P0, &[BOLT, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(BRYNHILDR),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("no card is played on a turn without a lore counter")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        // The instant in hand is castable, so the player is asked.
        .hand(P0, &[BRYNHILDR, BOLT])
        .library(P0, &[props::REMOVAL.card, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(BRYNHILDR),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, props::REMOVAL.card, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            // Passing, or the one in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // Its second chapter: the creature cast next can attack at once, and only that one.
    Scenario::new("the next creature spell of the turn becomes a creature with haste")
        .interaction(&[LIONS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS])
        .hand(P0, &[BRYNHILDR, LIONS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(BRYNHILDR),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(LIONS),
            Resolve,
            Resolve,
            ME.controls(LIONS, 1),
            ME.passes(),
            ME.attacks_with(LIONS),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    // The Saga leaves with its first chapter on the stack, and the counter was put this turn.
    Scenario::new("the card is played this turn after its Saga left first")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BRYNHILDR, BOLT])
        .library(P0, &[ISLAND, FOREST])
        .actions(&[
            ME.casts(BRYNHILDR),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BRYNHILDR),
            Resolve,
            ME.controls(BRYNHILDR, 0),
            Resolve,
            ME.plays(ISLAND),
            ME.controls(ISLAND, 1),
        ]),
];

/// "If a nontoken creature an opponent controls would die, instead exile it and you gain 2 life."
/// and "Put target creature card exiled with The Darkness Crystal onto the battlefield tapped
/// under your control with two additional +1/+1 counters on it."
pub const EXILED_INSTEAD_OF_DYING: &[Scenario] = &[
    Scenario::new("an opponent's creature is exiled, and comes back under your control")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[CRYSTAL, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Exile, BEARS, 1),
            ME.life(22),
            ME.activates(CRYSTAL, 2),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 2),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("your own creature dies")
        .interaction(&[BOLT])
        .battlefield(P0, &[CRYSTAL, MOUNTAIN, BEARS])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
        ]),
    Scenario::new("an opponent's token dies")
        .interaction(&[BOLT, ALARM])
        .battlefield(P0, &[CRYSTAL, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[ALARM])
        .actions(&[
            ME.passes(),
            THEM.casts(ALARM),
            Resolve,
            THEM.controls(SOLDIER, 2),
            ME.casts(BOLT),
            ME.targets(SOLDIER),
            Resolve,
            THEM.controls(SOLDIER, 1),
            ME.life(20),
        ]),
    Scenario::new("each creature exiled at once gains its life")
        .interaction(&[names::PYROCLASM])
        .battlefield(P0, &[CRYSTAL, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::PYROCLASM])
        .battlefield(P1, &[BEARS, BEARS])
        .actions(&[
            ME.casts(names::PYROCLASM),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 2),
            ME.life(24),
        ]),
    // Lethal damage is a state-based action; the creature's controller chooses between The
    // Darkness Crystal and Rest in Peace (CR 616.1).
    Scenario::new("lethal damage beside Rest in Peace chooses The Darkness Crystal")
        .interaction(&[BOLT, PEACE])
        .battlefield(P0, &[CRYSTAL, PEACE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.picks(CRYSTAL),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
            ME.life(22),
        ]),
    Scenario::new("lethal damage beside Rest in Peace chooses Rest in Peace")
        .interaction(&[BOLT, PEACE])
        .battlefield(P0, &[CRYSTAL, PEACE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.picks(PEACE),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
            ME.life(20),
        ]),
];

/// "If a triggered ability of another creature you control of the chosen type triggers, it triggers
/// an additional time."
const OF_THE_CHOSEN_TYPE: &[Scenario] = &[
    Scenario::new(
        "a creature of the chosen type triggers twice as the permanent that chose enters",
    )
    .interaction(&[WARDEN])
    .battlefield(P0, &[WARDEN, PLAINS, PLAINS, PLAINS, PLAINS])
    .battlefield(P1, &[WARDEN])
    .hand(P0, &[THRONE])
    .actions(&[
        ME.casts(THRONE),
        Resolve,
        ME.chooses_named("Human"),
        stack(3),
        Resolve,
        Resolve,
        Resolve,
        ME.life(22),
        THEM.life(21),
    ]),
    Scenario::new("a creature of another type than the chosen one triggers once")
        .interaction(&[WARDEN])
        .battlefield(P0, &[WARDEN, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[THRONE])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_named("Golem"),
            Resolve,
            stack(0),
            ME.life(21),
        ]),
    Scenario::new("two that chose the same type have an ability trigger three times")
        .interaction(&[WARDEN])
        .battlefield(P0, &[WARDEN])
        .permanents(P0, &[Permanent::new(PLAINS); 8])
        .hand(P0, &[THRONE, THRONE])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_named("Human"),
            Resolve,
            Resolve,
            ME.casts(THRONE),
            Resolve,
            ME.chooses_named("Human"),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.life(25),
        ]),
    // CR 603.10a: the ability looks back in time to the Human as it last existed.
    Scenario::new("a creature of the chosen type triggers twice as it dies")
        .interaction(&[TRAVELER, BOLT])
        .battlefield(P0, &[TRAVELER, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[THRONE, BOLT])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_named("Human"),
            ME.casts(BOLT),
            ME.targets(TRAVELER),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.controls("Spirit Token", 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CHOCOBO, A_LAND_OR_BIRD_ENTERING),
    (THRONE, OF_THE_CHOSEN_TYPE),
    (CLOUD, OF_ITSELF_OR_ITS_EQUIPMENT),
    (MASAMUNE, A_CREATURE_DYING),
    (MASAMUNE, WHILE_IT_ATTACKS),
    (BRYNHILDR, DURING_A_LORE_TURN),
    (CRYSTAL, EXILED_INSTEAD_OF_DYING),
];
