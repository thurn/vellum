//! Costs whose spell or permanent later reads what paid them: the creature sacrificed for emerge
//! ([CR 702.119a]) and the creatures that convoked a spell ([CR 702.51a]), each as it last existed
//! on the battlefield ([CR 608.2h]); and an escape cost that exiles from two zones ([CR 702.138a]).
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
//! [CR 702.119a]: https://yawgatog.com/resources/magic-rules/#R702119a
//! [CR 702.138a]: https://yawgatog.com/resources/magic-rules/#R702138a

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

pub const ADIPOSE: &str = names::ADIPOSE_OFFSPRING;
pub const DUST: &str = names::EVERYTHING_COMES_TO_DUST;
pub const HATCHLING: &str = names::LUNAR_HATCHLING;
const ALIEN: &str = "Alien Token";
const WALL: &str = names::WALL_OF_OMENS;
const WORKHORSE: &str = names::WORKHORSE;
const SPHERE: &str = names::SPHERE_OF_RESISTANCE;
const BOLT: &str = names::LIGHTNING_BOLT;
const LION: &str = names::JAMURAAN_LION;
const CARACAL: &str = names::REGAL_CARACAL;
const ELVES: &str = names::LLANOWAR_ELVES;
const SCIMITAR: &str = props::EQUIPMENT.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const DUAL: &str = names::TROPICAL_ISLAND;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Player 0 casts `card` for the one alternative cost it prints.
const fn for_its_other_cost(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Whether player 0 may cast Lunar Hatchling from their graveyard now. The Ornithopter in hand of
/// each scenario that asks gives them something to do, so that they are given priority.
const fn escapes(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card: HATCHLING,
        available,
    })
}

/// Adipose Offspring: "When this creature enters, create a 2/2 white Alien creature token. If this
/// creature's emerge cost was paid, instead create X of those tokens, where X is the sacrificed
/// creature's toughness."
pub const EMERGED: &[Scenario] = &[
    // The Wall is a 0/4 of mana value 2, so four Plains pay {5}{W} less {2}. The counter makes its
    // toughness 5 on the battlefield, and 4 in the graveyard.
    Scenario::new("emerge counts the toughness the creature had on the battlefield")
        .interaction(&[WALL])
        .battlefield(P0, &[PLAINS; 4])
        .permanents(
            P0,
            &[Permanent::new(WALL).counters(CounterKind::PlusOne, 1)],
        )
        .hand(P0, &[ADIPOSE])
        .actions(&[
            for_its_other_cost(ADIPOSE),
            ME.has(Zone::Graveyard, WALL, 1),
            ME.tapped(PLAINS, 4),
            Resolve,
            Resolve,
            ME.controls(ADIPOSE, 1),
            ME.controls(ALIEN, 5),
        ]),
    Scenario::new("cast for its mana cost it makes one token")
        .interaction(&[WALL])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, WALL])
        .hand(P0, &[ADIPOSE])
        .actions(&[
            ME.casts(ADIPOSE),
            Resolve,
            Resolve,
            ME.controls(WALL, 1),
            ME.controls(ALIEN, 1),
        ]),
    // Two Spheres make the emerge cost {7}{W}, and Workhorse's mana value of 6 takes it to {1}{W}.
    // Its last counter pays the {1}, so it is a 0/0 as it is sacrificed: the emerge cost was paid,
    // and X is 0.
    Scenario::new("a creature sacrificed with no toughness makes no tokens")
        .interaction(&[WORKHORSE, SPHERE])
        .battlefield(P0, &[PLAINS, SPHERE, SPHERE])
        .permanents(
            P0,
            &[Permanent::new(WORKHORSE).counters(CounterKind::PlusOne, 1)],
        )
        .hand(P0, &[ADIPOSE])
        .actions(&[
            for_its_other_cost(ADIPOSE),
            ME.has(Zone::Graveyard, WORKHORSE, 1),
            Resolve,
            Resolve,
            ME.controls(ADIPOSE, 1),
            ME.controls(ALIEN, 0),
        ]),
    Scenario::new("it still counts the toughness after it has died")
        .interaction(&[WALL, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, WALL])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[ADIPOSE])
        .hand(P1, &[BOLT])
        .actions(&[
            for_its_other_cost(ADIPOSE),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(ADIPOSE),
            Resolve,
            // With nothing left to cast, both players pass and the ability resolves.
            ME.has(Zone::Graveyard, ADIPOSE, 1),
            ME.controls(ALIEN, 4),
        ]),
    // The copy was made with the emerge cost paid, and reads the Wall that paid for the original.
    Scenario::new("a copy of the spell counts the same creature")
        .interaction(&[WALL, names::DOUBLE_MAJOR])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, FOREST, ISLAND, WALL])
        .hand(P0, &[ADIPOSE, names::DOUBLE_MAJOR])
        .actions(&[
            for_its_other_cost(ADIPOSE),
            ME.casts(names::DOUBLE_MAJOR),
            Resolve,
            Resolve,
            Resolve,
            ME.controls(ADIPOSE, 1),
            ME.controls(ALIEN, 4),
            Resolve,
            Resolve,
            ME.controls(ADIPOSE, 2),
            ME.controls(ALIEN, 8),
        ]),
];

/// Everything Comes to Dust: "Exile all creatures except those that share a creature type with a
/// creature that convoked this spell, all artifacts, and all enchantments."
pub const SPARED: &[Scenario] = &[
    // Nine Plains and the Lion, a Cat, pay {7}{W}{W}{W}. The Caracal is a Cat too.
    Scenario::new("creatures that share a type with a convoking creature stay")
        .interaction(&[LION, CARACAL, ELVES, ANTHEM])
        .battlefield(P0, &[PLAINS; 9])
        .permanents(P0, &[Permanent::new(LION), Permanent::new(ANTHEM)])
        .battlefield(P1, &[CARACAL, ELVES, SCIMITAR])
        .hand(P0, &[DUST])
        .actions(&[
            ME.casts(DUST),
            ME.tapped(LION, 1),
            Resolve,
            ME.controls(LION, 1),
            ME.controls(PLAINS, 9),
            ME.has(Zone::Exile, ANTHEM, 1),
            THEM.controls(CARACAL, 1),
            THEM.has(Zone::Exile, ELVES, 1),
            THEM.has(Zone::Exile, SCIMITAR, 1),
        ]),
    Scenario::new("with no convoking creature every creature is exiled")
        .interaction(&[CARACAL])
        .battlefield(P0, &[PLAINS; 10])
        .battlefield(P1, &[CARACAL])
        .hand(P0, &[DUST])
        .actions(&[ME.casts(DUST), Resolve, THEM.has(Zone::Exile, CARACAL, 1)]),
    // The Lion's creature types are read as it last existed on the battlefield.
    Scenario::new("a convoking creature that died still spares its type")
        .interaction(&[LION, CARACAL, ELVES, BOLT])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, LION,
            ],
        )
        .battlefield(P1, &[CARACAL, ELVES, MOUNTAIN])
        .hand(P0, &[DUST])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(DUST),
            THEM.casts(BOLT),
            THEM.targets(LION),
            Resolve,
            // With nothing left to cast, both players pass and the spell resolves.
            ME.has(Zone::Graveyard, LION, 1),
            THEM.controls(CARACAL, 1),
            THEM.has(Zone::Exile, ELVES, 1),
        ]),
    Scenario::new("a copy of the spell spares what the original does")
        .interaction(&[LION, CARACAL, ELVES, names::REVERBERATE])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, LION,
            ],
        )
        .battlefield(P1, &[CARACAL, ELVES, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DUST])
        .hand(P1, &[names::REVERBERATE])
        .actions(&[
            ME.casts(DUST),
            THEM.casts(names::REVERBERATE),
            Resolve,
            Resolve,
            ME.controls(LION, 1),
            THEM.controls(CARACAL, 1),
            THEM.has(Zone::Exile, ELVES, 1),
        ]),
];

/// Lunar Hatchling: "Escape—{4}{G}{U}, Exile a land you control, Exile five other cards from your
/// graveyard."
pub const FROM_TWO_ZONES: &[Scenario] = &[
    // A land that was tapped for the spell's mana is exiled for its cost all the same.
    Scenario::new("escape exiles a tapped land and five cards from the graveyard")
        .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[HATCHLING, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            for_its_other_cost(HATCHLING),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(ISLAND),
            ME.has(Zone::Exile, ISLAND, 1),
            ME.has(Zone::Exile, PLAINS, 5),
            ME.tapped(FOREST, 3),
            ME.tapped(ISLAND, 2),
            Resolve,
            ME.pt(HATCHLING, 6, 6),
        ]),
    // The lands are alike, so which of them is exiled is asked of no one.
    Scenario::new("escape exiles one of six like lands that paid for it")
        .interaction(&[DUAL])
        .battlefield(P0, &[DUAL; 6])
        .graveyard(P0, &[HATCHLING, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            for_its_other_cost(HATCHLING),
            ME.has(Zone::Exile, DUAL, 1),
            ME.has(Zone::Exile, PLAINS, 5),
            ME.tapped(DUAL, 5),
            Resolve,
            ME.pt(HATCHLING, 6, 6),
        ]),
    Scenario::new("escape needs all five other cards")
        .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[HATCHLING, PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P1, &[PLAINS])
        .hand(P0, &[THOPTER])
        .actions(&[escapes(false)]),
    // Creatures pay the mana, and the opponent's land is not one "you control".
    Scenario::new("escape needs a land of its caster's")
        .interaction(&[names::BIRDS_OF_PARADISE])
        .battlefield(P0, &[names::BIRDS_OF_PARADISE; 6])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[THOPTER])
        .graveyard(P0, &[HATCHLING, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[escapes(false)]),
];
