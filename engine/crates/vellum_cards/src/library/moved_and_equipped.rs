//! Scenarios for abilities that trigger again as a permanent enters or leaves, for a creature that
//! untaps only for a counter, for a spell that can't be copied, for equip abilities at instant
//! speed and for {0}, for the abilities of an opponent's lands, and for a mana ability with {X} in
//! its cost.

use vellum_card::{Colors, CounterKind, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GANDALF: &str = names::GANDALF_THE_WHITE;
const RELIC: &str = names::CRYOGEN_RELIC;
const ARTIST: &str = names::BLOOD_ARTIST;
const LEECHCRAFT: &str = names::BEWITCHING_LEECHCRAFT;
const DISPLAY: &str = names::DISPLAY_OF_POWER;
const TWINCAST: &str = names::TWINCAST;
const BOLT: &str = names::LIGHTNING_BOLT;
const FORGE: &str = names::FORGE_ANEW;
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
const GREATSWORD: &str = names::DARK_KNIGHTS_GREATSWORD;
const PACT: &str = names::PACT_WEAPON;
const FLAIL: &str = names::BLOODTHORN_FLAIL;
const HAMMER: &str = names::COLOSSUS_HAMMER;
const DYNAHEIR: &str = names::DYNAHEIR_INVOKER_ADEPT;
const SHARKEY: &str = names::SHARKEY_TYRANT_OF_THE_SHIRE;
const ROADS: &str = names::FOUL_ROADS;
const PILOT: &str = "Pilot Token";
const ROCKETS: &str = names::WIZARDS_ROCKETS;
const BEAR: &str = props::VANILLA.card;

/// "If a legendary permanent or an artifact entering or leaving the battlefield causes a triggered
/// ability of a permanent you control to trigger, that ability triggers an additional time."
const AGAIN: &[Scenario] = &[
    Scenario::new("Gandalf the White lets artifact and legendary spells be cast at instant speed")
        .battlefield(P0, &[GANDALF, names::ISLAND, names::ISLAND, names::PLAINS])
        .hand(P0, &[RELIC, names::YOSHIMARU_EVER_FAITHFUL, BEAR])
        .interaction(&[RELIC, names::YOSHIMARU_EVER_FAITHFUL])
        .library(P0, &[names::PLAINS; 6])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            // Passing, the artifact or the legendary creature, and not the other creature.
            ME.deciding(DecisionKind::Priority, 3),
            ME.casts(names::YOSHIMARU_EVER_FAITHFUL),
            Resolve,
            ME.controls(names::YOSHIMARU_EVER_FAITHFUL, 1),
        ]),
    Scenario::new("Gandalf the White lets no opponent cast an artifact at instant speed")
        .battlefield(P0, &[GANDALF])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::MOUNTAIN])
        .hand(P1, &[RELIC, BOLT])
        .interaction(&[RELIC, BOLT])
        // Passing or the Bolt.
        .actions(&[THEM.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Gandalf the White has an artifact's enters and leaves abilities trigger twice")
        .battlefield(
            P0,
            &[
                GANDALF,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[RELIC, names::BOOMERANG])
        .interaction(&[RELIC, names::BOOMERANG])
        .library(P0, &[names::PLAINS; 6])
        .actions(&[
            ME.casts(RELIC),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
            // It leaves for a hand, not a graveyard.
            ME.casts(names::BOOMERANG),
            ME.targets(RELIC),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 4),
        ]),
    Scenario::new("Gandalf the White dying causes a triggered ability to trigger twice")
        .battlefield(P0, &[GANDALF, ARTIST])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[names::MURDER])
        .interaction(&[names::MURDER, ARTIST])
        .actions(&[
            THEM.casts(names::MURDER),
            THEM.targets(GANDALF),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new(
        "Gandalf the White does nothing as a creature neither legendary nor artifact dies",
    )
    .battlefield(P0, &[GANDALF, ARTIST, BEAR])
    .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
    .hand(P1, &[names::MURDER])
    .interaction(&[names::MURDER, ARTIST])
    .actions(&[
        THEM.casts(names::MURDER),
        THEM.targets(BEAR),
        Resolve,
        ME.targets_player(THEM),
        stack(1),
        Resolve,
        THEM.life(19),
    ]),
];

/// "If this creature would untap during your untap step, remove a +1/+1 counter from it instead. If
/// you do, untap it."
const UNTAPS_FOR_A_COUNTER: &[Scenario] = &[
    Scenario::new("Bewitching Leechcraft's creature untaps for a counter until it has none")
        .permanents(
            P1,
            &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .hand(P0, &[LEECHCRAFT])
        .library(P0, &[names::ISLAND; 3])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(LEECHCRAFT),
            Resolve,
            Resolve,
            THEM.tapped(BEAR, 1),
            advance_to(2, TurnStep::Upkeep),
            THEM.tapped(BEAR, 0),
            THEM.counters(BEAR, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("A tapped creature with Bewitching Leechcraft and no counter stays tapped")
        .permanents(P1, &[Permanent::new(BEAR).tapped()])
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .hand(P0, &[LEECHCRAFT])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(LEECHCRAFT),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.tapped(BEAR, 1),
        ]),
    Scenario::new("Two Bewitching Leechcrafts each take a counter before the creature untaps")
        .permanents(
            P1,
            &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 3)],
        )
        .battlefield(P0, &[names::ISLAND; 4])
        .hand(P0, &[LEECHCRAFT, LEECHCRAFT])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(LEECHCRAFT),
            Resolve,
            Resolve,
            ME.casts(LEECHCRAFT),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.tapped(BEAR, 0),
            THEM.counters(BEAR, CounterKind::PlusOne, 1),
        ]),
];

/// "This spell can't be copied. Copy any number of target instant and/or sorcery spells."
const UNCOPYABLE: &[Scenario] = &[
    Scenario::new("Display of Power copies two spells")
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[DISPLAY, BOLT, names::LAVA_SPIKE])
        .interaction(&[BOLT, names::LAVA_SPIKE])
        .actions(&[
            ME.casts(names::LAVA_SPIKE),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(DISPLAY),
            ME.target_count(2),
            ME.targets(names::LAVA_SPIKE),
            Resolve,
            // The order in which the two copies are made.
            ME.chooses(DecisionKind::ChooseObject, names::LAVA_SPIKE),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(4),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            THEM.life(8),
        ]),
    Scenario::new("Display of Power copies Lightning Bolt before Shock")
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[DISPLAY, BOLT, names::SHOCK])
        .interaction(&[BOLT, names::SHOCK])
        .actions(&[
            ME.casts(names::SHOCK),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(DISPLAY),
            ME.target_count(2),
            ME.targets(names::SHOCK),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, BOLT),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(4),
            // The copy made first is the lower of the two, so the other resolves first.
            Resolve,
            THEM.life(18),
            Resolve,
            THEM.life(15),
            Resolve,
            THEM.life(12),
            Resolve,
            THEM.life(10),
        ]),
    Scenario::new("Display of Power copies Shock before Lightning Bolt")
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[DISPLAY, BOLT, names::SHOCK])
        .interaction(&[BOLT, names::SHOCK])
        .actions(&[
            ME.casts(names::SHOCK),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(DISPLAY),
            ME.target_count(2),
            ME.targets(names::SHOCK),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, names::SHOCK),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(4),
            // The copy made first is the lower of the two, so the other resolves first.
            Resolve,
            THEM.life(17),
            Resolve,
            THEM.life(15),
            Resolve,
            THEM.life(12),
            Resolve,
            THEM.life(10),
        ]),
    Scenario::new("Display of Power copies three spells in the order chosen")
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[DISPLAY, BOLT, names::SHOCK, names::LIGHTNING_HELIX])
        .interaction(&[BOLT, names::SHOCK, names::LIGHTNING_HELIX])
        .actions(&[
            ME.casts(names::LIGHTNING_HELIX),
            ME.targets_player(THEM),
            ME.casts(names::SHOCK),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(DISPLAY),
            ME.target_count(3),
            ME.targets(names::LIGHTNING_HELIX),
            ME.targets(names::SHOCK),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, BOLT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::ChooseObject, names::LIGHTNING_HELIX),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(6),
            // Shock, copied last, resolves first, then Lightning Helix and Lightning Bolt.
            Resolve,
            THEM.life(18),
            ME.life(20),
            Resolve,
            THEM.life(15),
            ME.life(23),
            Resolve,
            THEM.life(12),
            ME.life(23),
        ]),
    Scenario::new("Twincast targets Display of Power and makes no copy of it")
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[DISPLAY, BOLT, TWINCAST])
        .interaction(&[BOLT, TWINCAST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(DISPLAY),
            ME.target_count(1),
            ME.casts(TWINCAST),
            ME.targets(DISPLAY),
            Resolve,
            // The Bolt and Display of Power: a copy of it would be a third.
            stack(2),
        ]),
];

/// "During your turn, you may activate equip abilities any time you could cast an instant. You may
/// pay {0} rather than pay the equip cost of the first equip ability you activate during each of
/// your turns."
const EQUIPS: &[Scenario] = &[
    Scenario::new("Forge Anew equips for {0} once, and at instant speed, during your turn")
        .battlefield(P0, &[FORGE, SCIMITAR, BEAR, names::PLAINS])
        .at(1, P0, TurnStep::Upkeep)
        .actions(&[
            ME.activates(SCIMITAR, 1),
            Resolve,
            ME.pt(BEAR, 3, 2),
            ME.tapped(names::PLAINS, 0),
            // The second one costs what it says, though it targets the same creature.
            ME.activates(SCIMITAR, 1),
            Resolve,
            ME.tapped(names::PLAINS, 1),
            ME.can_activate(SCIMITAR, false),
        ]),
    Scenario::new("Forge Anew lets no equip ability be activated during another player's turn")
        .battlefield(P0, &[FORGE, SCIMITAR, BEAR, names::PLAINS, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        // Passing or the Bolt.
        .actions(&[
            ME.deciding(DecisionKind::Priority, 2),
            ME.can_activate(SCIMITAR, false),
        ]),
    Scenario::new("Forge Anew pays {0} instead of an equip cost of life")
        .battlefield(P0, &[FORGE, GREATSWORD, BEAR])
        .interaction(&[GREATSWORD])
        .life(P0, 2)
        .actions(&[
            ME.activates(GREATSWORD, 2),
            Resolve,
            ME.life(2),
            ME.pt(BEAR, 5, 1),
        ]),
    // The answers to a choice between costs are their places: the printed cost's alternatives,
    // or the printed cost itself, and {0}.
    Scenario::new("Forge Anew lets the player discard for Pact Weapon's equip cost, not pay {0}")
        .battlefield(P0, &[FORGE, PACT, BEAR])
        .hand(P0, &[BOLT])
        .interaction(&[PACT, BOLT])
        .actions(&[
            ME.activates(PACT, 2),
            ME.chooses_number(1),
            Resolve,
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Hand, BOLT, 0),
        ]),
    Scenario::new("Forge Anew pays {0} for Pact Weapon and the card is kept")
        .battlefield(P0, &[FORGE, PACT, BEAR])
        .hand(P0, &[BOLT])
        .interaction(&[PACT, BOLT])
        .actions(&[
            ME.activates(PACT, 2),
            ME.chooses_number(0),
            Resolve,
            ME.has(Zone::Hand, BOLT, 1),
        ]),
    Scenario::new("Forge Anew adds {0} to the choices of Bloodthorn Flail's equip cost")
        .battlefield(
            P0,
            &[
                FORGE,
                FLAIL,
                BEAR,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[BOLT])
        .interaction(&[FLAIL, BOLT])
        .actions(&[
            ME.activates(FLAIL, 1),
            // Discarding, which is the second printed alternative.
            ME.chooses_number(1),
            Resolve,
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.tapped(names::PLAINS, 0),
        ]),
    Scenario::new("Forge Anew lets the player spend mana on an equip that Dynaheir waits to copy")
        .battlefield(
            P0,
            &[
                FORGE,
                DYNAHEIR,
                HAMMER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .interaction(&[DYNAHEIR, HAMMER])
        .actions(&[
            ME.activates(DYNAHEIR, 1),
            Resolve,
            ME.activates(HAMMER, 1),
            ME.chooses_number(1),
            ME.tapped(names::PLAINS, 8),
        ]),
];

/// "Activated abilities of lands your opponents control can't be activated unless they're mana
/// abilities. Sharkey has all activated abilities of lands your opponents control except mana
/// abilities. Mana of any type can be spent to activate Sharkey's abilities."
const LANDS_LENT: &[Scenario] = &[
    Scenario::new("Sharkey activates an opposing land's ability with mana of any type")
        .battlefield(P0, &[SHARKEY, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[ROADS])
        .interaction(&[ROADS])
        .actions(&[
            ME.activates_lent(SHARKEY, 0, 0),
            ME.tapped(names::ISLAND, 2),
            Resolve,
            ME.has(Zone::Graveyard, SHARKEY, 1),
            ME.controls(PILOT, 1),
        ]),
    Scenario::new("Sharkey stops an opponent's land but not its mana ability")
        .battlefield(P0, &[SHARKEY])
        .battlefield(P1, &[ROADS, names::SWAMP, names::SWAMP])
        .hand(P1, &[names::DARK_RITUAL])
        .interaction(&[ROADS, names::DARK_RITUAL])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.can_activate(ROADS, false),
            THEM.activates(ROADS, 1),
            THEM.mana(ManaColor::Black, 1),
        ]),
];

/// "{X}, {T}, Sacrifice this artifact: Add X mana in any combination of colors."
const X_FOR_MANA: &[Scenario] = &[
    Scenario::new("Wizard's Rockets turns two mana into two of any colors")
        .battlefield(P0, &[ROCKETS, names::FOREST, names::FOREST])
        .library(P0, &[names::ISLAND; 2])
        .actions(&[
            ME.activates(ROCKETS, 1),
            // 0, 1 or 2 with two lands.
            ME.deciding(DecisionKind::X, 3),
            ME.x(2),
            ME.chooses_color(Colors::BLUE),
            ME.chooses_color(Colors::RED),
            ME.mana(ManaColor::Blue, 1),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Green, 0),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Wizard's Rockets is sacrificed for an X of 0 and its owner draws a card")
        .battlefield(P0, &[ROCKETS])
        .library(P0, &[names::ISLAND; 2])
        .actions(&[
            ME.activates(ROCKETS, 1),
            Resolve,
            ME.has(Zone::Graveyard, ROCKETS, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Wizard's Rockets pays for a spell of two other colors")
        .battlefield(P0, &[ROCKETS, names::FOREST, names::FOREST, names::FOREST])
        .hand(P0, &[names::ELECTROLYZE])
        .library(P0, &[names::ISLAND; 3])
        .interaction(&[names::ELECTROLYZE])
        .actions(&[
            ME.casts(names::ELECTROLYZE),
            ME.target_count(1),
            ME.targets_player(THEM),
            ME.has(Zone::Graveyard, ROCKETS, 1),
            ME.tapped(names::FOREST, 3),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::GANDALF_THE_WHITE, AGAIN),
    (names::BEWITCHING_LEECHCRAFT, UNTAPS_FOR_A_COUNTER),
    (names::DISPLAY_OF_POWER, UNCOPYABLE),
    (names::FORGE_ANEW, EQUIPS),
    (names::SHARKEY_TYRANT_OF_THE_SHIRE, LANDS_LENT),
    (names::WIZARDS_ROCKETS, X_FOR_MANA),
];
