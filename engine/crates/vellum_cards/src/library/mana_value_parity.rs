//! What a permanent forbids its controller's opponents by whether a mana value is even: casting
//! spells ([CR 601.3]) and blocking ([CR 509.1b]). The mana value of a spell counts the X chosen for
//! it, and that of a permanent counts 0 ([CR 202.3e]).
//!
//! [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013

use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const WINNOWER: &str = names::VOID_WINNOWER;
/// A 2/1 for {1}{U}, whose mana value is 2.
const EVEN: &str = props::VANILLA.card;
/// A 3/2 with flash for {2}{B}, whose mana value is 3.
const ODD: &str = props::FLASH_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
/// {X}: a 0/0 that enters with X +1/+1 counters.
const ENDLESS: &str = names::ENDLESS_ONE;
/// {X}{G}.
const HYDRA: &str = names::MISTCUTTER_HYDRA;
/// {X}{R}: X damage to any target.
const BLAZE: &str = names::BLAZE;
/// {X}{X}.
const BALLISTA: &str = names::WALKING_BALLISTA;
/// {2}{W}, with a morph cost.
const ROOST: &str = names::WATCHER_OF_THE_ROOST;
/// {3}{U}{U}, or 1 life and a blue card.
const FORCE: &str = names::FORCE_OF_WILL;
/// {3}{B}, or 4 life for a player with a Swamp.
const SNUFF: &str = names::SNUFF_OUT;
/// {W}, and {1}{U}: each is cast from a graveyard as its back face, which has no mana cost.
const VETERAN: &str = names::LUNARCH_VETERAN;
const ANGLER: &str = names::BAITHOOK_ANGLER;
const RAISE: &str = names::RAISE_THE_ALARM;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Whether `player` can cast `card` from `zone`.
const fn can_cast(player: Player, zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone,
        card,
        available,
    })
}

/// "Your opponents can't cast spells with even mana values."
pub const CASTS: &[Scenario] = &[
    Scenario::new("an opponent of Void Winnower casts odd spells, and its controller any")
        .hand(P0, &[EVEN, ODD, props::COLORLESS_CREATURE.card])
        .battlefield(P0, &[ISLAND, SWAMP, SWAMP])
        .hand(P1, &[INSTANT])
        .battlefield(P1, &[WINNOWER, ISLAND, ISLAND])
        .actions(&[
            can_cast(ME, Zone::Hand, EVEN, false),
            // Zero is even.
            can_cast(ME, Zone::Hand, props::COLORLESS_CREATURE.card, false),
            ME.casts(ODD),
            THEM.casts(INSTANT),
            ME.has(Zone::Graveyard, ODD, 1),
        ]),
    Scenario::new("paying another cost doesn't change whether a mana value is even")
        .interaction(&[FORCE, SNUFF, names::RAGING_GOBLIN])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[FORCE, SNUFF, INSTANT])
        .battlefield(P0, &[SWAMP])
        .hand(P1, &[names::RAGING_GOBLIN, INSTANT])
        .battlefield(P1, &[WINNOWER, MOUNTAIN, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(names::RAGING_GOBLIN),
            THEM.passes(),
            can_cast(ME, Zone::Hand, SNUFF, false),
            Action::Cast {
                player: P0,
                card: FORCE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            THEM.has(Zone::Graveyard, names::RAGING_GOBLIN, 1),
            ME.life(19),
        ]),
    Scenario::new("Endless One can be cast with X equal to 5 but not with X equal to 6")
        .interaction(&[ENDLESS])
        .hand(P0, &[ENDLESS])
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[WINNOWER])
        .actions(&[
            ME.casts(ENDLESS),
            // 1, 3 and 5.
            ME.deciding(DecisionKind::X, 3),
            ME.x(5),
            Resolve,
            ME.pt(ENDLESS, 5, 5),
        ]),
    Scenario::new("a spell with {X} and one more mana needs an even X")
        .interaction(&[BLAZE])
        .hand(P0, &[BLAZE])
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[WINNOWER])
        .actions(&[
            ME.casts(BLAZE),
            // 0, 2 and 4.
            ME.deciding(DecisionKind::X, 3),
            ME.x(4),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("a spell with {X}{X} has an even mana value for every X")
        .interaction(&[BALLISTA])
        .hand(P0, &[BALLISTA, ODD])
        .battlefield(P0, &[SWAMP; 6])
        .battlefield(P1, &[WINNOWER])
        .actions(&[
            can_cast(ME, Zone::Hand, BALLISTA, false),
            can_cast(ME, Zone::Hand, ODD, true),
        ]),
    Scenario::new("a face-down creature spell has mana value 0")
        .interaction(&[ROOST])
        .hand(P0, &[ROOST, ODD])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[WINNOWER])
        .actions(&[
            // No land makes the {W} to cast it face up, whose mana value is 3.
            can_cast(ME, Zone::Hand, ROOST, false),
            can_cast(ME, Zone::Hand, ODD, true),
        ]),
    Scenario::new("a spell cast transformed has the mana value of its front face")
        .interaction(&[VETERAN, ANGLER])
        .graveyard(P0, &[VETERAN, ANGLER])
        .battlefield(P0, &[ISLAND, PLAINS])
        .battlefield(P1, &[WINNOWER])
        .actions(&[
            can_cast(ME, Zone::Graveyard, ANGLER, false),
            Action::Cast {
                player: P0,
                card: VETERAN,
                face: FaceIx::BACK,
                costs: Castings::only(0),
            },
            Resolve,
            ME.controls("Luminous Phantom", 1),
        ]),
];

/// "Your opponents can't block with creatures with even mana values."
pub const BLOCKS: &[Scenario] = &[
    Scenario::new("X is 0 on the battlefield, and a token has mana value 0")
        .interaction(&[ENDLESS, HYDRA, RAISE])
        .battlefield(P0, &[WINNOWER, EVEN])
        // The game has the tokens of the cards in it.
        .library(P1, &[RAISE])
        .battlefield(P1, &[EVEN, ODD, PLAINS, PLAINS, PLAINS])
        .permanents(
            P1,
            &[
                Permanent::new(ENDLESS).counters(CounterKind::PlusOne, 3),
                Permanent::new(HYDRA).counters(CounterKind::PlusOne, 3),
                Permanent::token("Soldier Token"),
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(EVEN),
            ME.done_attacking(),
            // Done, the creature with mana value 3 and the Hydra, whose {X}{G} counts 1.
            THEM.deciding(DecisionKind::Blocker, 3),
            THEM.chooses(DecisionKind::Blocker, ODD),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            ME.has(Zone::Graveyard, EVEN, 1),
        ]),
    Scenario::new("a face-down creature can't block an opponent who controls Void Winnower")
        .battlefield(P0, &[WINNOWER, EVEN])
        .battlefield(P1, &[ODD])
        .permanents(P1, &[Permanent::new(INSTANT).manifested()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(EVEN),
            ME.done_attacking(),
            // Done and the creature with mana value 3.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("the creatures of Void Winnower's controller block whatever their mana values")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[WINNOWER, EVEN, ODD])
        .battlefield(P1, &[EVEN])
        .actions(&[
            THEM.attacks_with(EVEN),
            ME.deciding(DecisionKind::Blocker, 4),
            ME.chooses(DecisionKind::Blocker, EVEN),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(20),
            THEM.has(Zone::Graveyard, EVEN, 1),
        ]),
    POD.titled("each opponent of Void Winnower is restricted, and only they are")
        .interaction(&[ADELINE, URZA, REKI])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[INSTANT, ODD])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, EVEN])
        .hand(P1, &[EVEN])
        .battlefield(P1, &[WINNOWER, EVEN, ISLAND, ISLAND])
        .hand(P2, &[INSTANT, ODD])
        .battlefield(P2, &[ISLAND, ISLAND, SWAMP, EVEN])
        .actions(&[
            Player(P1).casts(EVEN),
            can_cast(Player(P2), Zone::Hand, INSTANT, false),
            Player(P2).casts(ODD),
            can_cast(Player(P0), Zone::Hand, INSTANT, false),
            Player(P0).casts(ODD),
            Player(P1).controls(EVEN, 2),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(WINNOWER),
            attacks(Player(P1), Player(P2)),
            Player(P1).attacks_with(EVEN),
            attacks(Player(P1), Player(P0)),
            Player(P2).deciding(DecisionKind::Blocker, 2),
            Player(P2).chooses(DecisionKind::Blocker, ODD),
            Player(P0).deciding(DecisionKind::Blocker, 2),
            Player(P0).chooses(DecisionKind::Blocker, ODD),
            advance_to(2, TurnStep::EndOfCombat),
            Player(P2).life(40),
            Player(P2).has(Zone::Graveyard, ODD, 1),
            Player(P0).life(40),
            Player(P1).has(Zone::Graveyard, EVEN, 1),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(WINNOWER, CASTS), (WINNOWER, BLOCKS)];
