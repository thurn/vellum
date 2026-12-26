//! Replacement effects that a resolving spell or ability starts for a while: Walk-In Closet //
//! Forgotten Cellar's "if a card would be put into your graveyard from anywhere this turn, exile
//! it instead", beside its permission to cast spells from the graveyard, and Mistcaller's "until end
//! of turn, if a nontoken creature would enter and it wasn't cast, exile it instead".

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ROOM: &str = names::WALK_IN_CLOSET_FORGOTTEN_CELLAR;
const CELLAR: &str = names::FORGOTTEN_CELLAR;
const BEARS: &str = names::GRIZZLY_BEARS;
const PREY: &str = names::PREY_UPON;
const GROWTH: &str = names::GIANT_GROWTH;
const ARTIST: &str = names::BLOOD_ARTIST;
/// A card that Forests can't cast.
const FILLER: &str = props::FLIER.card;
const SPAWN: &str = "Eldrazi Spawn Token";
const FOREST: Permanent = Permanent::new(names::FOREST);
const CLOSET: Permanent = Permanent::new(ROOM).doors(true, false);

/// "Effects that use the word 'instead' are replacement effects." ([CR 614.1a]) The one a
/// resolving ability starts lasts as long as it says (see CR 611.2a), and applies to each card
/// that would be put into that player's graveyard, from anywhere. A token is no card, and a
/// creature exiled instead did not die.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Forgotten Cellar casts from the graveyard and exiles the instant that resolves")
        .interaction(&[GROWTH])
        .permanents(
            P0,
            &[
                CLOSET, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .graveyard(P0, &[BEARS, GROWTH])
        .actions(&[
            ME.unlocks(ROOM, CELLAR),
            stack(1),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(GROWTH),
            Resolve,
            ME.pt(BEARS, 5, 5),
            ME.has(Zone::Exile, GROWTH, 1),
            ME.has(Zone::Graveyard, GROWTH, 0),
        ]),
    Scenario::new("Forgotten Cellar exiles your dying creature and not an opponent's")
        .interaction(&[PREY, ARTIST])
        .permanents(
            P0,
            &[
                CLOSET,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                Permanent::new(BEARS),
                Permanent::new(ARTIST),
            ],
        )
        .hand(P0, &[PREY])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.unlocks(ROOM, CELLAR),
            stack(1),
            Resolve,
            ME.casts(PREY),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, PREY, 1),
            // Only the opponent's creature died.
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            stack(0),
            THEM.life(19),
            ME.life(21),
        ]),
    Scenario::new("a token still dies under Forgotten Cellar")
        .interaction(&[PREY, ARTIST, names::NEST_INVADER])
        .permanents(
            P0,
            &[
                CLOSET,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                Permanent::new(ARTIST),
                Permanent::token(SPAWN),
            ],
        )
        .hand(P0, &[PREY, names::NEST_INVADER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.unlocks(ROOM, CELLAR),
            stack(1),
            Resolve,
            ME.casts(PREY),
            ME.targets(SPAWN),
            Resolve,
            ME.controls(SPAWN, 0),
            ME.has(Zone::Exile, SPAWN, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            ME.life(21),
        ]),
    Scenario::new("Forgotten Cellar's permission and replacement end with the turn")
        .interaction(&[PREY])
        .permanents(
            P0,
            &[
                CLOSET,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                Permanent::new(BEARS).sick(),
            ],
        )
        .hand(P0, &[PREY])
        .library(P0, &[FILLER; 3])
        .library(P1, &[FILLER; 3])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.unlocks(ROOM, CELLAR),
            stack(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(PREY),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, PREY, 1),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    // "This turn" effects end in the cleanup step after the player discards to hand size (see
    // CR 514.1 and CR 514.2).
    Scenario::new("a card discarded to hand size under Forgotten Cellar is exiled")
        .permanents(P0, &[CLOSET, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[FILLER; 8])
        .library(P1, &[FILLER; 3])
        .actions(&[
            ME.unlocks(ROOM, CELLAR),
            stack(1),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Exile, 1),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("two Forgotten Cellars exile together and nothing is asked")
        .interaction(&[PREY])
        .permanents(
            P0,
            &[
                CLOSET,
                CLOSET,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                Permanent::new(BEARS),
            ],
        )
        .hand(P0, &[PREY])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.unlocks(ROOM, CELLAR),
            stack(1),
            Resolve,
            ME.unlocks(ROOM, CELLAR),
            stack(1),
            Resolve,
            ME.casts(PREY),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, PREY, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
];

const ECLIPSE: &str = names::MALICIOUS_ECLIPSE;
const SHOCK: &str = names::SHOCK;
const GIANT: &str = names::HILL_GIANT;
/// A creature with flash and 2 toughness.
const BLADE: &str = props::FLASH_CREATURE.card;

/// Malicious Eclipse in hand with its mana.
const fn eclipse(name: &'static str) -> Scenario {
    Scenario::new(name).hand(P0, &[ECLIPSE])
}

/// "If a creature an opponent controls would die this turn, exile it instead." It is about the
/// creatures there are as each would die, not those there were as the spell resolved
/// ([CR 611.2c]): "A continuous effect generated by the resolution of a spell or ability that
/// doesn’t modify the characteristics or change the controller of any objects modifies the rules
/// of the game, so it can affect objects that weren’t affected when that continuous effect
/// began."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
const ECLIPSE_SCENARIOS: &[Scenario] = &[
    eclipse("Malicious Eclipse exiles an opponent's dying creature and not its caster's")
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP, BEARS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(ECLIPSE),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
    eclipse("Malicious Eclipse exiles a creature cast after it resolved")
        .interaction(&[SHOCK])
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::SWAMP, names::MOUNTAIN],
        )
        .hand(P0, &[ECLIPSE, SHOCK])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.casts(ECLIPSE),
            Resolve,
            ME.passes(),
            THEM.casts(BLADE),
            Resolve,
            THEM.pt(BLADE, 3, 2),
            ME.casts(SHOCK),
            ME.targets(BLADE),
            Resolve,
            THEM.has(Zone::Exile, BLADE, 1),
        ]),
    // A countered creature spell never was a creature that died.
    eclipse("Malicious Eclipse leaves a countered creature spell to the graveyard")
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[ECLIPSE, names::COUNTERSPELL])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.casts(ECLIPSE),
            Resolve,
            ME.passes(),
            THEM.casts(BLADE),
            ME.casts(names::COUNTERSPELL),
            Resolve,
            THEM.has(Zone::Graveyard, BLADE, 1),
            THEM.has(Zone::Exile, BLADE, 0),
        ]),
    eclipse("Malicious Eclipse asks who controls the creature as it dies")
        .interaction(&[SHOCK, names::CONTROL_MAGIC, GIANT])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[ECLIPSE, SHOCK, names::CONTROL_MAGIC])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(ECLIPSE),
            Resolve,
            THEM.pt(GIANT, 1, 1),
            ME.casts(names::CONTROL_MAGIC),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.has(Zone::Exile, GIANT, 0),
        ]),
    eclipse("Malicious Eclipse exiles nothing once its turn has ended")
        .interaction(&[SHOCK, GIANT])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[ECLIPSE, SHOCK, SHOCK])
        .battlefield(P1, &[GIANT])
        .library(P1, &[FILLER; 3])
        .actions(&[
            ME.casts(ECLIPSE),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.pt(GIANT, 3, 3),
            THEM.passes(),
            ME.casts(SHOCK),
            ME.targets(GIANT),
            Resolve,
            THEM.passes(),
            ME.casts(SHOCK),
            ME.targets(GIANT),
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.has(Zone::Exile, GIANT, 0),
        ]),
];

const MISTCALLER: &str = names::MISTCALLER;
const REANIMATE: &str = names::REANIMATE;
const WISP: &str = names::FLICKERWISP;
const IMPERSONATOR: &str = names::CLEVER_IMPERSONATOR;
const EQUIPMENT: &str = props::EQUIPMENT.card;

/// "Until end of turn, if a nontoken creature would enter and it wasn't cast, exile it instead."
/// It is about whatever would enter while it lasts (see CR 611.2c), whose characteristics are those
/// it would have on the battlefield ([CR 614.12]): "To determine which replacement effects apply and
/// how they apply, check the characteristics of the permanent as it would exist on the battlefield".
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
const MISTCALLER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Mistcaller exiles a reanimated creature only until its turn ends")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[MISTCALLER, names::SWAMP, names::SWAMP])
        .hand(P0, &[REANIMATE, REANIMATE])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[GIANT])
        .library(P0, &[FILLER; 3])
        .library(P1, &[FILLER; 3])
        .actions(&[
            ME.activates(MISTCALLER, 0),
            Resolve,
            ME.casts(REANIMATE),
            ME.targets(GIANT),
            Resolve,
            ME.controls(GIANT, 0),
            THEM.has(Zone::Exile, GIANT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(REANIMATE),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, BEARS, 0),
        ]),
    Scenario::new("a creature entering as a noncreature copy returns through Mistcaller's effect")
        .interaction(&[WISP, IMPERSONATOR, names::GLORIOUS_ANTHEM])
        .permanents(
            P0,
            &[
                Permanent::new(names::GLORIOUS_ANTHEM),
                Permanent::new(IMPERSONATOR).counters(CounterKind::PlusOne, 1),
                Permanent::new(EQUIPMENT),
                Permanent::new(MISTCALLER),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
            ],
        )
        .hand(P0, &[WISP])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::PLAINS])
        .actions(&[
            ME.activates(MISTCALLER, 0),
            Resolve,
            ME.casts(WISP),
            Resolve,
            ME.targets(IMPERSONATOR),
            Resolve,
            ME.has(Zone::Exile, IMPERSONATOR, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(EQUIPMENT),
            ME.controls(EQUIPMENT, 2),
            ME.has(Zone::Exile, IMPERSONATOR, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ROOM, SCENARIOS),
    (ECLIPSE, ECLIPSE_SCENARIOS),
    (MISTCALLER, MISTCALLER_SCENARIOS),
];
