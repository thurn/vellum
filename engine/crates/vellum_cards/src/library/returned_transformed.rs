//! A double-faced card that returns transformed from the graveyard: after its own death in the
//! turn it fought ([CR 603.7c]), or after the creature it enchanted has died ([CR 400.7f]). The
//! ability finds only the object that its first move made ([CR 400.7e]).
//!
//! [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
//! [CR 400.7f]: https://yawgatog.com/resources/magic-rules/#R4007f
//! [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c

use vellum_card::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to, stack};

use crate::names;

const GUARDIAN: &str = names::GOLDEN_GUARDIAN;
const GARRISON: &str = "Gold-Forge Garrison";
const JOURNEY: &str = names::JOURNEY_TO_ETERNITY;
const ATZAL: &str = "Atzal, Cave of Eternity";
/// Its ability, which goes on the stack under what the sacrifice triggers, sacrifices a creature
/// and makes no mana.
const PIT: &str = names::SPAWNING_PIT;
/// The token that the Pit makes.
const SPAWN: &str = "Spawn Token";
const BOLT: &str = names::LIGHTNING_BOLT;
const CONTROL: &str = names::CONTROL_MAGIC;
/// Under the first player's control it gives them something to do at every priority, so the game
/// stops for them after the opponent has acted.
const CRYPT: &str = names::TORMODS_CRYPT;
const DISK: &str = names::NEVINYRRALS_DISK;
const OOZE: &str = names::SCAVENGING_OOZE;
const SEIZING: &str = names::BLIND_WITH_ANGER;
/// A 2/2, which a fight with the Guardian kills and which leaves the Guardian alive.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 5/5, which kills the Guardian in a fight.
const DRAGON: &str = names::SHIVAN_DRAGON;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

/// "This creature fights another target creature you control. When this creature dies this turn,
/// return it to the battlefield transformed under your control."
const FOUGHT: &[Scenario] = &[
    // The fight deals its damage first, and the Guardian dies as state-based actions are next
    // checked, once the delayed ability exists.
    Scenario::new("Golden Guardian returns as a land when its fight kills it")
        .interaction(&[DRAGON])
        .battlefield(P0, &[GUARDIAN, DRAGON, ISLAND, ISLAND])
        .actions(&[
            ME.activates(GUARDIAN, 0),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.has(Zone::Graveyard, GUARDIAN, 1),
            stack(1),
            Resolve,
            ME.controls(GARRISON, 1),
            ME.creature(GARRISON, false),
            ME.tapped(GARRISON, 0),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("Golden Guardian returns when it is sacrificed after a fight it survived")
        .interaction(&[PIT])
        .battlefield(P0, &[GUARDIAN, BEARS, PIT, ISLAND, ISLAND])
        .actions(&[
            ME.activates(GUARDIAN, 0),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(GUARDIAN, 1),
            stack(0),
            ME.activates(PIT, 0),
            stack(2),
            Resolve,
            ME.controls(GARRISON, 1),
        ]),
    Scenario::new("Golden Guardian does not return when it dies in a later turn")
        .interaction(&[PIT])
        .battlefield(P0, &[GUARDIAN, BEARS, PIT, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(GUARDIAN, 0),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.activates(PIT, 0),
            stack(0),
            ME.has(Zone::Graveyard, GUARDIAN, 1),
        ]),
    // Two delayed abilities trigger. The second finds no card where the first death put it.
    Scenario::new("two activations of Golden Guardian return it once")
        .interaction(&[DRAGON])
        .battlefield(
            P0,
            &[GUARDIAN, BEARS, DRAGON, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .actions(&[
            ME.activates(GUARDIAN, 0),
            ME.targets(BEARS),
            Resolve,
            ME.controls(GUARDIAN, 1),
            ME.activates(GUARDIAN, 0),
            Resolve,
            ME.has(Zone::Graveyard, GUARDIAN, 1),
            stack(2),
            Resolve,
            ME.controls(GARRISON, 1),
            Resolve,
            ME.controls(GARRISON, 1),
            stack(0),
        ]),
    // "Your control" is that of the player who activated the ability (see CR 603.7d).
    Scenario::new("Golden Guardian returns to the activating player after it was taken")
        .interaction(&[CRYPT, PIT, SEIZING])
        .battlefield(P0, &[CRYPT, GUARDIAN, BEARS, ISLAND, ISLAND])
        .battlefield(P1, &[PIT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SEIZING])
        .actions(&[
            ME.activates(GUARDIAN, 0),
            Resolve,
            ME.passes(),
            THEM.casts(SEIZING),
            Resolve,
            THEM.controls(GUARDIAN, 1),
            ME.passes(),
            THEM.activates(PIT, 0),
            Resolve,
            ME.controls(GARRISON, 1),
            THEM.controls(GARRISON, 0),
        ]),
    // The card dies into its owner's graveyard and returns to the player who took it.
    Scenario::new("an opponent's Golden Guardian returns to the player who took it")
        .interaction(&[DRAGON, CONTROL])
        .battlefield(
            P0,
            &[DRAGON, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[CONTROL])
        .battlefield(P1, &[GUARDIAN])
        .actions(&[
            ME.casts(CONTROL),
            ME.targets(GUARDIAN),
            Resolve,
            ME.activates(GUARDIAN, 0),
            Resolve,
            THEM.has(Zone::Graveyard, GUARDIAN, 1),
            Resolve,
            ME.controls(GARRISON, 1),
            THEM.controls(GARRISON, 0),
        ]),
    Scenario::new("Golden Guardian stays in exile when it leaves the graveyard in response")
        .interaction(&[DRAGON, CRYPT])
        .battlefield(P0, &[GUARDIAN, DRAGON, CRYPT, ISLAND, ISLAND])
        .actions(&[
            ME.activates(GUARDIAN, 0),
            Resolve,
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Exile, GUARDIAN, 1),
            stack(1),
            Resolve,
            ME.controls(GARRISON, 0),
            ME.has(Zone::Exile, GUARDIAN, 1),
        ]),
    // The ability doesn't resolve (see CR 608.2b), so it creates no delayed ability.
    Scenario::new("Golden Guardian does not return when its ability had no legal target")
        .interaction(&[BOLT, PIT])
        .battlefield(P0, &[GUARDIAN, BEARS, PIT, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(GUARDIAN, 0),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            stack(0),
            ME.activates(PIT, 0),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, GUARDIAN, 1),
        ]),
    Scenario::new("Golden Guardian does not return when it died before its ability resolved")
        .interaction(&[PIT])
        .battlefield(P0, &[GUARDIAN, BEARS, PIT, ISLAND, ISLAND])
        .actions(&[
            ME.activates(GUARDIAN, 0),
            ME.activates(PIT, 0),
            ME.picks(GUARDIAN),
            Resolve,
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, GUARDIAN, 1),
        ]),
];

/// "When enchanted creature dies, return it to the battlefield under your control, then return
/// this card to the battlefield transformed under your control."
const ENCHANTED: &[Scenario] = &[
    Scenario::new("Journey to Eternity returns the creature and itself as a land")
        .interaction(&[PIT])
        .battlefield(P0, &[BEARS, PIT, SWAMP, FOREST, FOREST])
        .hand(P0, &[JOURNEY])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            ME.activates(PIT, 0),
            // The Aura has followed as a state-based action.
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, JOURNEY, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(ATZAL, 1),
            ME.creature(ATZAL, false),
            ME.tapped(ATZAL, 0),
        ]),
    Scenario::new("Journey to Eternity returns both when they die at the same time")
        .interaction(&[DISK])
        .battlefield(P0, &[BEARS, DISK, SWAMP, FOREST, FOREST, ISLAND])
        .hand(P0, &[JOURNEY])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            ME.activates(DISK, 1),
            Resolve,
            ME.has(Zone::Graveyard, JOURNEY, 1),
            stack(1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(ATZAL, 1),
        ]),
    Scenario::new("Journey to Eternity returns alone when the creature was a token")
        .interaction(&[PIT])
        .permanents(P0, &[Permanent::token(SPAWN)])
        .battlefield(P0, &[PIT, SWAMP, FOREST, FOREST])
        .hand(P0, &[JOURNEY])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            ME.activates(PIT, 0),
            Resolve,
            ME.controls(SPAWN, 0),
            ME.controls(ATZAL, 1),
        ]),
    Scenario::new("Journey to Eternity returns when only the creature is exiled in response")
        .interaction(&[PIT, OOZE])
        .battlefield(P0, &[BEARS, PIT, SWAMP, FOREST, FOREST, FOREST, OOZE])
        .hand(P0, &[JOURNEY])
        .actions(&[
            ME.casts(JOURNEY),
            ME.targets(BEARS),
            Resolve,
            ME.activates(PIT, 0),
            ME.picks(BEARS),
            ME.activates(OOZE, 0),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 0),
            ME.controls(ATZAL, 1),
        ]),
    Scenario::new("the creature returns when only Journey to Eternity is exiled in response")
        .interaction(&[PIT, OOZE])
        .battlefield(P0, &[BEARS, PIT, SWAMP, FOREST, FOREST, FOREST, OOZE])
        .hand(P0, &[JOURNEY])
        .actions(&[
            ME.casts(JOURNEY),
            ME.targets(BEARS),
            Resolve,
            ME.activates(PIT, 0),
            ME.picks(BEARS),
            ME.activates(OOZE, 0),
            ME.targets(JOURNEY),
            Resolve,
            ME.has(Zone::Exile, JOURNEY, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(ATZAL, 0),
            ME.has(Zone::Exile, JOURNEY, 1),
        ]),
    // The creature comes back from its owner's graveyard, to the Aura's controller.
    Scenario::new("Journey to Eternity returns an opponent's creature to the Aura's controller")
        .interaction(&[PIT, CONTROL])
        .battlefield(
            P0,
            &[PIT, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, FOREST, FOREST],
        )
        .hand(P0, &[CONTROL, JOURNEY])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(CONTROL),
            Resolve,
            ME.casts(JOURNEY),
            Resolve,
            ME.activates(PIT, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
            ME.controls(ATZAL, 1),
        ]),
    Scenario::new("Atzal, Cave of Eternity returns a creature card from your graveyard")
        .permanents(P0, &[Permanent::new(JOURNEY).transformed()])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, SWAMP, FOREST])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[BEARS])
        .actions(&[
            ME.activates(ATZAL, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(ATZAL, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GUARDIAN, FOUGHT), (JOURNEY, ENCHANTED)];
