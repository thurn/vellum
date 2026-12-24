//! Permissions of permanents to play cards from exile and a graveyard, and mana of any type for
//! some spells ([CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows
//! that player to cast it and no rule or effect prohibits that player from casting it."
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::names;

const VIZIER: &str = names::VIZIER_OF_THE_MENAGERIE;
const TINYBONES: &str = names::TINYBONES_BAUBLE_BURGLAR;
const MULDROTHA: &str = names::MULDROTHA_THE_GRAVETIDE;
const ELVES: &str = names::LLANOWAR_ELVES;
const BOLT: &str = names::LIGHTNING_BOLT;
const MYR: &str = names::SILVER_MYR;
const OTHER_MYR: &str = names::COPPER_MYR;

/// "You can spend mana of any type to cast creature spells." ([CR 609.4b]), from a hand and from
/// the top of a library, and not to cast other spells.
///
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
const ANY_TYPE_FOR_CREATURES: &[Scenario] = &[
    Scenario::new("Blue mana casts green creatures from a hand and from the top of a library")
        .interaction(&[ELVES, names::ELVISH_MYSTIC])
        .battlefield(P0, &[VIZIER, names::ISLAND, names::ISLAND])
        .hand(P0, &[ELVES])
        .library(P0, &[names::ELVISH_MYSTIC, names::ISLAND])
        .actions(&[
            ME.casts(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
            ME.casts(names::ELVISH_MYSTIC),
            Resolve,
            ME.controls(names::ELVISH_MYSTIC, 1),
        ]),
    Scenario::new("Blue mana casts no red instant for the Vizier's controller")
        .interaction(&[ELVES, BOLT])
        .battlefield(P0, &[VIZIER, names::ISLAND])
        .hand(P0, &[ELVES, BOLT])
        .library(P0, &[names::ISLAND])
        .actions(&[
            // Passing, or the Elves.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// "Whenever an opponent discards a card, exile it from their graveyard with a stash counter on
/// it. During your turn, you may play cards you don't own with stash counters on them from exile,
/// and mana of any type can be spent to cast those spells."
const PLAYS_STASHED_CARDS: &[Scenario] = &[
    Scenario::new("A discarded creature card is stashed and cast for mana of any type")
        .interaction(&[names::MIND_ROT, ELVES])
        .battlefield(
            P0,
            &[
                TINYBONES,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::MIND_ROT])
        .hand(P1, &[ELVES, names::ISLAND])
        .actions(&[
            ME.casts(names::MIND_ROT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(ELVES),
            Action::order_trigger(P0, TINYBONES, 0),
            stack(2),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, ELVES, 1),
            THEM.has(Zone::Exile, names::ISLAND, 1),
            ME.casts(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
            // A land card among them is played as a land.
            ME.plays(names::ISLAND),
            ME.controls(names::ISLAND, 1),
        ]),
    Scenario::new("A stashed instant is not cast on another player's turn")
        .interaction(&[names::SHOCK, BOLT])
        .battlefield(
            P0,
            &[
                TINYBONES,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::SWAMP,
            ],
        )
        .hand(P0, &[BOLT])
        .hand(P1, &[names::SHOCK, names::ISLAND])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.activates(TINYBONES, 2),
            Resolve,
            THEM.picks(names::SHOCK),
            Resolve,
            THEM.has(Zone::Exile, names::SHOCK, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            // Passing, or the instant in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// "During each of your turns, you may play a land and cast a permanent spell of each permanent
/// type from your graveyard." The type of a spell with several is chosen as it is cast.
const PLAYS_ONE_OF_EACH_TYPE: &[Scenario] = &[
    Scenario::new("An artifact creature is cast as the artifact and another as the creature")
        .interaction(&[MYR, OTHER_MYR, ELVES])
        .battlefield(
            P0,
            &[
                MULDROTHA,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .graveyard(P0, &[MYR, OTHER_MYR, ELVES])
        .actions(&[
            ME.casts(MYR),
            ME.chooses_named("Artifact"),
            Resolve,
            ME.controls(MYR, 1),
            ME.casts(OTHER_MYR),
            Resolve,
            ME.controls(OTHER_MYR, 1),
            // The Elves in the graveyard are a second creature spell.
            ME.has(Zone::Graveyard, ELVES, 1),
            ME.can_activate(MULDROTHA, false),
        ]),
    Scenario::new("One land is played from the graveyard, and an instant is not cast from it")
        .interaction(&[names::PHYREXIAN_ARENA, BOLT])
        .battlefield(P0, &[MULDROTHA, names::SWAMP, names::SWAMP])
        .graveyard(P0, &[names::SWAMP, names::PHYREXIAN_ARENA, BOLT])
        .actions(&[
            ME.plays(names::SWAMP),
            ME.controls(names::SWAMP, 3),
            ME.casts(names::PHYREXIAN_ARENA),
            Resolve,
            ME.controls(names::PHYREXIAN_ARENA, 1),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VIZIER, ANY_TYPE_FOR_CREATURES),
    (TINYBONES, PLAYS_STASHED_CARDS),
    (MULDROTHA, PLAYS_ONE_OF_EACH_TYPE),
];
