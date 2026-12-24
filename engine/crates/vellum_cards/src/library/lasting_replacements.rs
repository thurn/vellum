//! Replacement effects that a resolving spell or ability starts for a while: Walk-In Closet //
//! Forgotten Cellar's "if a card would be put into your graveyard from anywhere this turn, exile
//! it instead", beside its permission to cast spells from the graveyard.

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

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ROOM, SCENARIOS)];
