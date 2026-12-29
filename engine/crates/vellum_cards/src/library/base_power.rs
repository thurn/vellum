//! Powers compared with the creature's own base power, and counters put on each creature by how far
//! its power is above it, and a dead creature's power compared with its base power ([CR 208.4b]): "These effects see that creature’s characteristics after
//! applying any characteristic-defining abilities and abilities that set power and/or toughness,
//! ignoring any effects and counters that modify power and/or toughness without setting them." Then
//! a condition that counts the counters of every kind together.
//!
//! [CR 208.4b]: https://yawgatog.com/resources/magic-rules/#R2084b

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const KUTZIL: &str = names::KUTZIL_MALAMET_EXEMPLAR;
const OKINEC: &str = names::SOVEREIGN_OKINEC_AHAU;
const WARDEN: &str = names::WARDEN_OF_THE_INNER_SKY;
const AUGMENTER: &str = names::RAPID_AUGMENTER;
const SQUEAK: &str = names::SWORD_OF_THE_SQUEAK;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const JASON: &str = names::JASON_BRIGHT_GLOWING_PROPHET;
/// A Zombie Avatar whose power and toughness count the Zombies on the battlefield and in graveyards.
const SOULLESS: &str = names::SOULLESS_ONE;
/// A 2/2 Zombie.
const GHOUL: &str = names::DIREGRAF_GHOUL;
const SWAMP: &str = names::SWAMP;
const BEARS: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

const fn raised(card: &'static str, by: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::PlusOne, by)
}

const DAMAGE_BY_RAISED: &[Scenario] = &[
    Scenario::new("Kutzil draws one card for two raised creatures that deal damage together")
        .permanents(
            P0,
            &[Permanent::new(KUTZIL), raised(BEARS, 1), raised(VANILLA, 1)],
        )
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(VANILLA),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Kutzil draws nothing for creatures at their base power")
        .interaction(&[names::TARMOGOYF])
        .battlefield(P0, &[KUTZIL, BEARS, names::TARMOGOYF])
        .graveyard(P1, &[BEARS, names::ISLAND, props::INSTANT.card])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.pt(names::TARMOGOYF, 3, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(names::TARMOGOYF),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // Its power is 2, the printed one, and its base power 1.
    Scenario::new("Kutzil compares with the base power that a spell set")
        .interaction(&[names::DIMINISH])
        .permanents(
            P0,
            &[
                Permanent::new(KUTZIL),
                raised(BEARS, 1),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::DIMINISH])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::DIMINISH),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const COUNTERS_BY_DIFFERENCE: &[Scenario] = &[
    Scenario::new("Sovereign Okinec Ahau doubles the rise of each creature you control")
        .permanents(
            P0,
            &[
                Permanent::new(OKINEC),
                raised(BEARS, 2),
                raised(VANILLA, 1),
                Permanent::new(THOPTER),
            ],
        )
        .permanents(P1, &[raised(BEARS, 1)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.counters(OKINEC, CounterKind::PlusOne, 0),
            ME.pt(BEARS, 6, 6),
            ME.pt(VANILLA, 4, 3),
            ME.pt(THOPTER, 0, 2),
            THEM.pt(BEARS, 3, 3),
        ]),
    // The counter on Okinec gives Formation Breaker +1/+2, after its own number was read.
    Scenario::new("Every difference is read before the first counter is put")
        .interaction(&[names::FORMATION_BREAKER, ANTHEM])
        .battlefield(P0, &[OKINEC, ANTHEM, names::FORMATION_BREAKER])
        .actions(&[
            ME.pt(names::FORMATION_BREAKER, 3, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            Resolve,
            ME.counters(OKINEC, CounterKind::PlusOne, 1),
            ME.counters(names::FORMATION_BREAKER, CounterKind::PlusOne, 1),
            ME.pt(names::FORMATION_BREAKER, 5, 5),
        ]),
    Scenario::new("A power that a spell set is the base of the difference")
        .interaction(&[names::DIMINISH])
        .permanents(
            P0,
            &[
                Permanent::new(OKINEC),
                raised(BEARS, 1),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::DIMINISH])
        .actions(&[
            ME.casts(names::DIMINISH),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    // Layer 7d switches the 0/2 to 2/0 and the enchantment keeps it alive.
    Scenario::new("A switched power is above the base power it leaves alone")
        .interaction(&[names::INSIDE_OUT, ANTHEM])
        .battlefield(P0, &[OKINEC, THOPTER, ANTHEM, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::INSIDE_OUT])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::INSIDE_OUT),
            ME.targets(THOPTER),
            Resolve,
            ME.pt(THOPTER, 3, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            Resolve,
            ME.counters(THOPTER, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("Each of two like tokens gets counters for its own difference alone")
        .interaction(&[
            names::DRAGON_FODDER,
            ANTHEM,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[OKINEC, ANTHEM, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::DRAGON_FODDER])
        .actions(&[
            Player(P0).casts(names::DRAGON_FODDER),
            Resolve,
            Player(P0).token_pt("Goblin Token", 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(OKINEC),
            Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            Player(P0).token_pt("Goblin Token", 3, 3),
        ]),
];

const COUNTERS_OF_EVERY_KIND: &[Scenario] = &[
    Scenario::new("Counters of three kinds give Warden of the Inner Sky flying and vigilance")
        .interaction(&[names::DARING_FIENDBONDER, names::ALCHEMISTS_ASSISTANT])
        .permanents(
            P0,
            &[
                raised(WARDEN, 1),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
            ],
        )
        .graveyard(
            P0,
            &[names::DARING_FIENDBONDER, names::ALCHEMISTS_ASSISTANT],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(names::DARING_FIENDBONDER, 1),
            ME.targets(WARDEN),
            Resolve,
            ME.activates(names::ALCHEMISTS_ASSISTANT, 0),
            ME.targets(WARDEN),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            ME.tapped(WARDEN, 0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Warden of the Inner Sky has no vigilance with two counters")
        .permanents(P0, &[raised(WARDEN, 2)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            ME.tapped(WARDEN, 1),
        ]),
    // The -1/-1 counter takes one +1/+1 counter with it (see CR 704.5q).
    Scenario::new("Warden of the Inner Sky loses vigilance with its third counter")
        .interaction(&[names::SCAR])
        .permanents(P0, &[raised(WARDEN, 3), Permanent::new(names::SWAMP)])
        .hand(P0, &[names::SCAR])
        .actions(&[
            ME.casts(names::SCAR),
            Resolve,
            ME.pt(WARDEN, 3, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            ME.tapped(WARDEN, 1),
        ]),
];

const RAPID_AUGMENTER_SCENARIOS: &[Scenario] = &[
    // Glorious Anthem raises Llanowar Elves to 2/2, but its base power is still 1 (CR 208.4b),
    // so it gains haste from Rapid Augmenter; because it was cast, the second trigger does not
    // fire.
    Scenario::new("Rapid Augmenter grants haste to a boosted base-power-1 creature without counting it uncast")
        .interaction(&[names::LLANOWAR_ELVES, ANTHEM])
        .battlefield(P0, &[AUGMENTER, ANTHEM, names::FOREST])
        .hand(P0, &[names::LLANOWAR_ELVES])
        .actions(&[
            ME.casts(names::LLANOWAR_ELVES),
            Resolve,
            // Haste trigger on stack; uncast trigger did not fire.
            stack(1),
            Resolve,
            ME.counters(AUGMENTER, CounterKind::PlusOne, 0),
            ME.pt(names::LLANOWAR_ELVES, 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::LLANOWAR_ELVES),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    // Reanimate puts a 2/2 onto the battlefield without casting it: the uncast trigger puts a
    // +1/+1 counter on Rapid Augmenter and makes it unblockable, while the 2/2 does not gain haste.
    Scenario::new("Rapid Augmenter grows and cannot be blocked for an uncast 2/2 without giving it haste")
        .interaction(&[names::REANIMATE])
        .battlefield(P0, &[AUGMENTER, names::SWAMP])
        .battlefield(P1, &[BEARS])
        .graveyard(P0, &[VANILLA])
        .hand(P0, &[names::REANIMATE])
        .actions(&[
            ME.casts(names::REANIMATE),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(AUGMENTER, CounterKind::PlusOne, 1),
            ME.pt(AUGMENTER, 2, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AUGMENTER),
            // Opponent's Grizzly Bears cannot block Rapid Augmenter this turn.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    // Reanimate puts a 1/1 onto the battlefield without casting it: both triggers fire (haste
    // for Llanowar Elves and +1/+1 counter + unblockable for Rapid Augmenter).
    Scenario::new("Rapid Augmenter triggers both abilities for an uncast base-power-1 creature")
        .interaction(&[names::REANIMATE, names::LLANOWAR_ELVES])
        .battlefield(P0, &[AUGMENTER, names::SWAMP])
        .graveyard(P0, &[names::LLANOWAR_ELVES])
        .hand(P0, &[names::REANIMATE])
        .actions(&[
            ME.casts(names::REANIMATE),
            Resolve,
            ME.answers(
                DecisionKind::TriggerOrder,
                Pick::Trigger {
                    card: AUGMENTER,
                    ability: 0,
                },
            ),
            stack(2),
            Resolve,
            Resolve,
            ME.counters(AUGMENTER, CounterKind::PlusOne, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::LLANOWAR_ELVES),
            ME.attacks_with(AUGMENTER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
];

const SWORD_OF_THE_SQUEAK_SCENARIOS: &[Scenario] = &[
    // Llanowar Elves (1/1) matches both base power 1 and base toughness 1, counting once.
    // Savannah Lions (2/1) matches base toughness 1, Rapid Augmenter (1/3) matches base power 1,
    // Grizzly Bears (2/2) matches neither, and opponent's 1/1 does not count. Bonus goes only to
    // the equipped creature.
    Scenario::new("Sword of the Squeak counts each matching creature you control once for the equipped creature")
        .interaction(&[names::LLANOWAR_ELVES, names::SAVANNAH_LIONS, AUGMENTER])
        .battlefield(
            P0,
            &[
                SQUEAK,
                BEARS,
                names::LLANOWAR_ELVES,
                names::SAVANNAH_LIONS,
                AUGMENTER,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[names::LLANOWAR_ELVES])
        .actions(&[
            ME.activates(SQUEAK, 2),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 5, 5),
            ME.pt(names::LLANOWAR_ELVES, 1, 1),
            ME.pt(names::SAVANNAH_LIONS, 2, 1),
            ME.pt(AUGMENTER, 1, 3),
        ]),
    // Diminish sets Grizzly Bears' base P/T to 1/1 (still boosted to 3/3 by Anthem + counter),
    // which Sword of the Squeak counts. Inside Out switches Ornithopter's 1/3 to 3/1 without
    // changing its 0/2 base P/T, so it is not counted.
    Scenario::new("Sword of the Squeak sees a set-to-1/1 effect under boosts and ignores a P/T switch")
        .interaction(&[names::DIMINISH, names::INSIDE_OUT, ANTHEM, names::HILL_GIANT])
        .permanents(
            P0,
            &[
                Permanent::new(SQUEAK),
                Permanent::new(names::HILL_GIANT),
                raised(BEARS, 1),
                Permanent::new(THOPTER),
                Permanent::new(ANTHEM),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::DIMINISH, names::INSIDE_OUT])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.activates(SQUEAK, 2),
            ME.targets(names::HILL_GIANT),
            Resolve,
            // No creature has base power or toughness 1 yet (Hill Giant 3/3, Bears 2/2, Thopter 0/2).
            ME.pt(names::HILL_GIANT, 4, 4),
            ME.casts(names::DIMINISH),
            ME.targets(BEARS),
            Resolve,
            // Bears is now base 1/1 (actual 3/3), so equipped Hill Giant gets +1/+1 -> 5/5.
            ME.pt(BEARS, 3, 3),
            ME.pt(names::HILL_GIANT, 5, 5),
            ME.casts(names::INSIDE_OUT),
            ME.targets(THOPTER),
            Resolve,
            // Thopter is now 3/1, but its base P/T is still 0/2, so Hill Giant stays 5/5.
            ME.pt(THOPTER, 3, 1),
            ME.pt(names::HILL_GIANT, 5, 5),
        ]),
    // Entering Rat triggers optional attach: accept on the first, decline on the second.
    Scenario::new("Sword of the Squeak attaches optionally when a Rat you control enters")
        .interaction(&[names::TYPHOID_RATS])
        .battlefield(P0, &[SQUEAK, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::TYPHOID_RATS, names::TYPHOID_RATS])
        .actions(&[
            ME.casts(names::TYPHOID_RATS),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.pt(names::TYPHOID_RATS, 2, 2),
            ME.casts(names::TYPHOID_RATS),
            Resolve,
            stack(1),
            Resolve,
            ME.no(),
            // First Rat is still equipped (now +2/+2 -> 3/3); second Rat is unequipped (1/1).
            ME.pt(names::TYPHOID_RATS, 3, 3),
        ]),
];

/// "If its power was different from its base power" reads both as the creature last existed on the
/// battlefield ([CR 603.10a]): "Some zone-change triggers look back in time. These are
/// leaves-the-battlefield abilities".
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
const POWER_OF_THE_DEAD: &[Scenario] = &[
    // The Zombie at its base power, the creature that is no Zombie, the opponent's Zombie, the
    // Zombie whose ability defines its power, and Jason Bright draw nothing.
    Scenario::new("Jason Bright draws for each raised Zombie of yours that dies with it")
        .interaction(&[names::DAMNATION, GHOUL, SOULLESS])
        .permanents(
            P0,
            &[
                Permanent::new(JASON),
                raised(GHOUL, 1),
                raised(GHOUL, 2),
                Permanent::new(GHOUL),
                Permanent::new(SOULLESS),
                raised(BEARS, 1),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .permanents(P1, &[raised(GHOUL, 1)])
        .hand(P0, &[names::DAMNATION])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.casts(names::DAMNATION),
            Resolve,
            Action::order_trigger(P0, JASON, 0),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Jason Bright draws nothing for a Zombie whose base power a spell set")
        .interaction(&[names::DIMINISH, names::MURDER, GHOUL])
        .battlefield(P0, &[JASON, GHOUL, names::ISLAND, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::DIMINISH, names::MURDER])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::DIMINISH),
            ME.targets(GHOUL),
            Resolve,
            ME.pt(GHOUL, 1, 1),
            ME.casts(names::MURDER),
            ME.targets(GHOUL),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // Its power is 2, the printed one, and its base power 1.
    Scenario::new("Jason Bright compares with the base power that a spell set")
        .interaction(&[names::DIMINISH, names::MURDER, GHOUL])
        .permanents(
            P0,
            &[
                Permanent::new(JASON),
                raised(GHOUL, 1),
                Permanent::new(names::ISLAND),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .hand(P0, &[names::DIMINISH, names::MURDER])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::DIMINISH),
            ME.targets(GHOUL),
            Resolve,
            ME.pt(GHOUL, 2, 2),
            ME.casts(names::MURDER),
            ME.targets(GHOUL),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Jason Bright draws for a Zombie whose power was below its base power")
        .interaction(&[names::DISFIGURE, GHOUL])
        .battlefield(P0, &[JASON, GHOUL, SWAMP])
        .hand(P0, &[names::DISFIGURE])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::DISFIGURE),
            ME.targets(GHOUL),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Jason Bright, a Zombie and a Mutant, draws one card for its own death")
        .interaction(&[names::MURDER])
        .permanents(
            P0,
            &[
                raised(JASON, 1),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .hand(P0, &[names::MURDER])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::MURDER),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KUTZIL, DAMAGE_BY_RAISED),
    (OKINEC, COUNTERS_BY_DIFFERENCE),
    (WARDEN, COUNTERS_OF_EVERY_KIND),
    (AUGMENTER, RAPID_AUGMENTER_SCENARIOS),
    (SQUEAK, SWORD_OF_THE_SQUEAK_SCENARIOS),
    (JASON, POWER_OF_THE_DEAD),
];
