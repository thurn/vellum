//! Paying life equal to a spell's mana value once on each of your turns
//! ([`vellum_card::Governed::LifeForManaValueOnce`]), conditional flash by source power parity,
//! and casting after a named turn step ([`vellum_card::TurnPoint::AfterStep`]).
//!
//! [CR 118.9a](https://yawgatog.com/resources/magic-rules/#R1189a): "Only one alternative cost can
//! be applied to any one spell as it's being cast."

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const DEMON: &str = names::DEMON_OF_FATES_DESIGN;
const ROOM: &str = names::CRAMPED_VENTS_ACCESS_MAZE;
const KIANNE: &str = names::KIANNE_CORRUPTED_MEMORY;
const RESET: &str = names::RESET;
const LEYLINE: &str = names::LEYLINE_OF_MUTATION;
const BEARS: &str = names::GRIZZLY_BEARS;
const DRAGON: &str = names::SHIVAN_DRAGON;
const DIVINATION: &str = names::DIVINATION;
const THALIA: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Paying life equal to mana value instead of mana cost (granted slot 3).
const FOR_LIFE: Castings = Castings::NONE.with_keyed(3);

const fn casts(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Demon of Fate's Design: once during each of your turns, cast an enchantment spell by paying
/// life equal to its mana value, plus its activated sacrifice ability.
pub const DEMON_SCENARIOS: &[Scenario] = &[
    // Leyline of Mutation has mana value 4. Paying life uses the turn's offer, so the second
    // copy in hand cannot be cast with no mana.
    Scenario::new("an enchantment spell is cast once per turn by paying life equal to mana value")
        .interaction(&[LEYLINE])
        .battlefield(P0, &[DEMON])
        .hand(P0, &[LEYLINE, LEYLINE])
        .actions(&[
            casts(LEYLINE, FOR_LIFE),
            Resolve,
            ME.controls(LEYLINE, 1),
            ME.life(16),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    // Two copies of Demon of Fate's Design each grant one offer per turn.
    Scenario::new("two copies each let an enchantment spell be cast for life on the same turn")
        .interaction(&[LEYLINE])
        .battlefield(P0, &[DEMON, DEMON])
        .hand(P0, &[LEYLINE, LEYLINE])
        .actions(&[
            casts(LEYLINE, FOR_LIFE),
            ME.chooses(DecisionKind::ChooseObject, DEMON),
            Resolve,
            casts(LEYLINE, FOR_LIFE),
            Resolve,
            ME.controls(LEYLINE, 2),
            ME.life(12),
        ]),
    // Cost increases still apply on top of the alternative life cost (CR 601.2f).
    Scenario::new("a tax is paid alongside life equal to mana value")
        .interaction(&[LEYLINE, THALIA])
        .battlefield(P0, &[DEMON, ISLAND])
        .battlefield(P1, &[THALIA])
        .hand(P0, &[LEYLINE])
        .actions(&[
            casts(LEYLINE, FOR_LIFE),
            Resolve,
            ME.controls(LEYLINE, 1),
            ME.life(16),
            ME.tapped(ISLAND, 1),
        ]),
    // Sacrificing another enchantment gives +X/+0 equal to its last known mana value (4).
    Scenario::new("sacrificing another enchantment pumps by its mana value")
        .interaction(&[LEYLINE])
        .battlefield(P0, &[DEMON, LEYLINE, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.activates(DEMON, 1),
            Resolve,
            ME.has(Zone::Graveyard, LEYLINE, 1),
            ME.pt(DEMON, 10, 6),
        ]),
];

/// Cramped Vents // Access Maze: locked door grants no offer, unlocked Access Maze casts from
/// hand for life, and unlocking Cramped Vents gains excess damage as life.
pub const ROOM_SCENARIOS: &[Scenario] = &[
    // With Access Maze locked (doors(true, false)), P0 has no mana and cannot cast Dragon
    // (only Pass and PlayLand(Island) are offered).
    Scenario::new("a locked Access Maze door does not let a spell be cast for life")
        .interaction(&[DRAGON])
        .permanents(P0, &[Permanent::new(ROOM).doors(true, false)])
        .hand(P0, &[DRAGON, ISLAND])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    // With Access Maze unlocked, Shivan Dragon (MV 6) can be cast from hand for 6 life.
    Scenario::new("an unlocked Access Maze lets a spell from hand be cast for life")
        .interaction(&[DRAGON])
        .permanents(P0, &[Permanent::new(ROOM).doors(false, true)])
        .hand(P0, &[DRAGON])
        .actions(&[
            casts(DRAGON, FOR_LIFE),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.life(14),
        ]),
    // Access Maze only applies during your own turn, not an opponent's turn: P1 casts Bolt
    // and passes, and P0 is not offered priority to cast Bolt for life.
    Scenario::new("Access Maze does not let you cast a spell for life on an opponent's turn")
        .interaction(&[names::LIGHTNING_BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(ROOM).doors(false, true)])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[names::LIGHTNING_BOLT, ISLAND])
        .actions(&[
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets_player(ME),
            THEM.passes(),
            ME.life(17),
        ]),
    // Casting Cramped Vents unlocks it on entry, dealing 6 damage to a 2/2 and gaining 4 life.
    Scenario::new("unlocking Cramped Vents gains life equal to excess damage")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[ROOM])
        .actions(&[
            ME.casts_face(ROOM, FaceIx::FRONT),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 0),
            ME.life(24),
        ]),
];

/// Kianne, Corrupted Memory: even power grants flash to noncreature spells; odd power grants
/// flash to creature spells.
pub const KIANNE_SCENARIOS: &[Scenario] = &[
    // Starts at 2/2 (even): during opponent's main phase P0 can cast Divination (sorcery)
    // as though it had flash, drawing 2 cards (+2/+2), and then draws for Turn 3 (+1/+1) -> 5/5.
    Scenario::new("even power grants flash to noncreature spells")
        .interaction(&[DIVINATION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KIANNE, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[ME.casts(DIVINATION), ME.pt(KIANNE, 5, 5)]),
    // With one +1/+1 counter Kianne is 3/3 (odd): during opponent's main phase P0 can cast
    // Grizzly Bears (creature) as though it had flash.
    Scenario::new("odd power grants flash to creature spells")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(KIANNE).counters(CounterKind::PlusOne, 1),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
            ],
        )
        .hand(P0, &[BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[ME.casts(BEARS), ME.controls(BEARS, 1)]),
];

/// Reset: cast only during an opponent's turn after their upkeep step.
pub const RESET_SCENARIOS: &[Scenario] = &[
    // During P0's own turn, Reset cannot be cast (only Pass and PlayLand(Island) are offered).
    Scenario::new("Reset cannot be cast on your own turn")
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[RESET, ISLAND])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    // During opponent's upkeep, Reset cannot be cast (only Pass and Bolt are offered).
    Scenario::new("Reset cannot be cast during an opponent's upkeep step")
        .interaction(&[names::LIGHTNING_BOLT])
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[RESET, names::LIGHTNING_BOLT])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    // After opponent's upkeep finishes (advancing from Turn 1 to Turn 2 PrecombatMain), Reset can
    // be cast and untaps all lands P0 controls.
    Scenario::new("Reset can be cast on an opponent's turn after upkeep")
        .permanents(
            P0,
            &[
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(MOUNTAIN).tapped(),
            ],
        )
        .hand(P0, &[RESET])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.casts(RESET),
            ME.tapped(ISLAND, 0),
            ME.tapped(MOUNTAIN, 0),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DEMON, DEMON_SCENARIOS),
    (ROOM, ROOM_SCENARIOS),
    (KIANNE, KIANNE_SCENARIOS),
    (RESET, RESET_SCENARIOS),
];
