//! What asks about each die of a roll and about the dice of the turn: a result counts as it is after
//! its modifiers ([CR 706.2]), a die ignored was never rolled ([CR 706.6]), each die of a roll
//! triggers by itself ([CR 603.2c]), and one of them can be the player's third of the turn. Atomwheel
//! Acrobats, Eelectrocute, Monoxa, Midway Manager, Resolute Veggiesaur and The Space Family
//! Goblinson.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_card::{Castings, CounterKind, FaceIx, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ACROBATS: &str = names::ATOMWHEEL_ACROBATS;
const EEL: &str = names::EELECTROCUTE;
const MONOXA: &str = names::MONOXA_MIDWAY_MANAGER;
const VEGGIESAUR: &str = names::RESOLUTE_VEGGIESAUR;
const FAMILY: &str = names::THE_SPACE_FAMILY_GOBLINSON;

/// "{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped
/// Treasure token for each even result."
const BOBBLEHEAD: &str = names::LUCK_BOBBLEHEAD;
/// "{5}{U}: Roll a d20."
const ROLLER: &str = names::ARCANE_INVESTIGATOR;
/// "If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest
/// roll."
const GUIDE: &str = names::PIXIE_GUIDE;
/// "Exile target spell. Roll a d20 and add that spell's mana value."
const GALE: &str = names::GALES_REDIRECTION;
/// Its emblem gives instant and sorcery cards in its owner's graveyard retrace.
const WRENN: &str = names::WRENN_AND_SIX;
const REMOVAL: &str = props::REMOVAL.card;
const LIGHTNING: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const COUNTERSPELL: &str = props::INSTANT.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Whether Eelectrocute can be cast from player 0's graveyard now.
const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card: EEL,
        available,
    })
}

/// Player 0 casts Eelectrocute from their graveyard by its own permission.
const REPLAYED: Action = Action::Cast {
    player: P0,
    card: EEL,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Player 0 casts Eelectrocute from their graveyard with retrace, another permission.
const RETRACED: Action = Action::Cast {
    player: P0,
    card: EEL,
    face: FaceIx::FRONT,
    costs: Castings::NONE.with_retrace(),
};

/// Player 0 has Eelectrocute in the graveyard and rolls two six-sided dice at a time.
const EELS: Scenario = Scenario::setup()
    .interaction(&[BOBBLEHEAD])
    .battlefield(P0, &[BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .graveyard(P0, &[EEL]);

/// Player 1 casts Grizzly Bears, mana value 2, into Gale's Redirection.
const MODIFIED: Scenario = Scenario::setup()
    .interaction(&[GALE])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN],
    )
    .hand(P0, &[GALE])
    .graveyard(P0, &[EEL])
    .battlefield(P1, &[FOREST, FOREST])
    .hand(P1, &[BEARS]);

const SIXES: &[Scenario] = &[
    MODIFIED
        .titled("a 4 that became a 6 lets Eelectrocute be cast from the graveyard")
        .rolls(&[4])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(GALE),
            THEM.has(Zone::Exile, BEARS, 1),
            REPLAYED,
            ME.targets_player(THEM),
            THEM.life(18),
            ME.has(Zone::Exile, EEL, 1),
        ]),
    MODIFIED
        .titled("a natural 6 that became an 8 does not let Eelectrocute be cast")
        // Something else to cast, so that player 0 is asked.
        .hand(P0, &[GALE, REMOVAL])
        .rolls(&[6])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(GALE),
            THEM.has(Zone::Exile, BEARS, 1),
            castable(false),
        ]),
    EELS.titled("a 6 that Pixie Guide ignores does not let Eelectrocute be cast")
        .interaction(&[ROLLER, GUIDE])
        .battlefield(P0, &[GUIDE, ROLLER, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(ISLAND); 6])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND, ISLAND])
        .rolls(&[6, 8])
        .actions(&[ME.activates(ROLLER, 0), Resolve, castable(false)]),
    EELS.titled("Eelectrocute cast from the graveyard costs its mana cost and is exiled")
        .rolls(&[6, 1])
        .actions(&[
            castable(false),
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            castable(true),
            REPLAYED,
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Exile, EEL, 1),
            ME.has(Zone::Graveyard, EEL, 0),
        ]),
    EELS.titled("Eelectrocute cast from the hand after a 6 can be cast again")
        .battlefield(P0, &[BOBBLEHEAD, BOBBLEHEAD])
        .permanents(P0, &[Permanent::new(MOUNTAIN); 5])
        .graveyard(P0, &[])
        .hand(P0, &[EEL])
        .rolls(&[6, 1])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            ME.casts(EEL),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Graveyard, EEL, 1),
            REPLAYED,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.has(Zone::Exile, EEL, 1),
        ]),
    EELS.titled("Eelectrocute cast from the graveyard is exiled when it is countered")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .rolls(&[6, 1])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            REPLAYED,
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            THEM.life(20),
            ME.has(Zone::Exile, EEL, 1),
        ]),
    EELS.titled("a 6 of an earlier turn does not let Eelectrocute be cast")
        .rolls(&[6, 1])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            castable(true),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            castable(false),
        ]),
    EELS.titled("another player's 6 does not let Eelectrocute be cast")
        .interaction(&[BOBBLEHEAD, LIGHTNING])
        .seats(3)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        // Something else to cast, so that player 0 is asked.
        .hand(P0, &[LIGHTNING])
        .battlefield(P1, &[BOBBLEHEAD, MOUNTAIN])
        .library(P2, &[ISLAND; 3])
        .rolls(&[6])
        .actions(&[
            THEM.activates(BOBBLEHEAD, 1),
            Resolve,
            THEM.controls("Treasure Token", 1),
            THEM.passes(),
            castable(false),
        ]),
    EELS.titled("Eelectrocute retraced after a 6 returns to the graveyard")
        .interaction(&[BOBBLEHEAD, WRENN])
        .permanents(
            P0,
            &[Permanent::new(WRENN).counters(CounterKind::Loyalty, 7)],
        )
        .battlefield(P0, &[BOBBLEHEAD, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FOREST])
        .rolls(&[6])
        .actions(&[
            ME.activates(WRENN, 2),
            Resolve,
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            RETRACED,
            ME.targets_player(THEM),
            ME.has(Zone::Graveyard, FOREST, 1),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Graveyard, EEL, 1),
            ME.has(Zone::Exile, EEL, 0),
        ]),
];

/// Player 0 can roll two dice at a time, twice.
const PAIRS: Scenario = Scenario::setup()
    .interaction(&[BOBBLEHEAD])
    .rolls(&[1, 3, 5, 5]);

const THIRD_DICE: &[Scenario] = &[
    PAIRS
        .titled("the first die of a second pair is Resolute Veggiesaur's third")
        .battlefield(
            P0,
            &[VEGGIESAUR, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN, MOUNTAIN],
        )
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            stack(0),
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            stack(1),
            Resolve,
            ME.pt(VEGGIESAUR, 4, 4),
        ]),
    PAIRS
        .titled("one die is the third for Resolute Veggiesaur and pumps The Space Family Goblinson")
        .interaction(&[BOBBLEHEAD, FAMILY])
        .battlefield(
            P0,
            &[
                VEGGIESAUR, FAMILY, BOBBLEHEAD, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            Action::order_trigger(P0, VEGGIESAUR, 0),
            stack(4),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.pt(VEGGIESAUR, 4, 4),
            ME.pt(FAMILY, 4, 4),
        ]),
    PAIRS
        .titled("each player's dice are counted apart for Resolute Veggiesaur")
        .seats(3)
        .battlefield(P0, &[VEGGIESAUR, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            ME.passes(),
            // Nobody can respond, so it resolves.
            THEM.activates(BOBBLEHEAD, 1),
            stack(0),
            ME.pt(VEGGIESAUR, 3, 3),
        ]),
];

const FAMILIES: &[Scenario] = &[
    PAIRS
        .titled("The Space Family Goblinson tramples for dice rolled before it arrived")
        .battlefield(P0, &[BOBBLEHEAD, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .permanents(
            P0,
            &[
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[FAMILY])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            ME.casts(FAMILY),
            Resolve,
            ME.pt(FAMILY, 1, 1),
            ME.counters(FAMILY, CounterKind::PlusOne, 0),
        ]),
    PAIRS
        .titled("three dice make The Space Family Goblinson a 4/4 that tramples over a blocker")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[FAMILY, BOBBLEHEAD, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(FAMILY, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FAMILY),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            ME.passes(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    PAIRS
        .titled("two dice make The Space Family Goblinson a 3/3 that does not trample")
        .battlefield(P0, &[FAMILY, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.pt(FAMILY, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FAMILY),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

const RESULTS: Scenario = Scenario::setup().interaction(&[BOBBLEHEAD]);

const LOW_ROLLS: &[Scenario] = &[RESULTS
    .titled("Atomwheel Acrobats gets counters for each 1 and 2 of one roll, and none for a 3")
    .battlefield(
        P0,
        &[ACROBATS, BOBBLEHEAD, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN],
    )
    .rolls(&[1, 2, 3])
    .actions(&[
        ME.activates(BOBBLEHEAD, 1),
        Resolve,
        Action::order_trigger(P0, ACROBATS, 0),
        stack(2),
        Resolve,
        Resolve,
        ME.pt(ACROBATS, 6, 5),
    ])];

const HIGH_ROLLS: &[Scenario] = &[
    RESULTS
        .titled("a 3 gives Monoxa first strike without lifelink")
        .battlefield(P0, &[MONOXA, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[3])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            stack(1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MONOXA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.life(20),
        ]),
    RESULTS
        .titled("a 5 gives Monoxa lifelink, which a 3 of the same roll does not take away")
        .battlefield(P0, &[MONOXA, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[5, 3])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            Action::order_trigger(P0, MONOXA, 0),
            stack(2),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MONOXA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.life(23),
        ]),
];

/// The scenarios by the card that has the effect.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EEL, SIXES),
    (VEGGIESAUR, THIRD_DICE),
    (FAMILY, FAMILIES),
    (ACROBATS, LOW_ROLLS),
    (MONOXA, HIGH_ROLLS),
];
