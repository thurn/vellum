//! Scenarios for costs that act on their own permanent, or on the one that granted the ability,
//! and for costs that counters pay ([CR 118.3]): "A player can't pay a cost without having the
//! necessary resources to pay it fully."
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use vellum_card::{Castings, CounterKind, FaceIx, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack, wins};

use crate::{names, props};

const POLE: &str = names::FISHING_POLE;
const HAMMER: &str = names::DECONSTRUCTION_HAMMER;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const IRONWORKS: &str = names::KRARK_CLAN_IRONWORKS;
const MAZE: &str = names::MAZES_END;
const TOME: &str = names::MAZEMIND_TOME;
const WURM: &str = names::QUILLED_GREATWURM;
const RAMOS: &str = names::RAMOS_DRAGON_ENGINE;
const SEASON: &str = names::DOUBLING_SEASON;

const BEAR: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;

const PLUS: CounterKind = CounterKind::PlusOne;
const PAGE: CounterKind = CounterKind::Page;
const BAIT: CounterKind = CounterKind::Bait;
const CHARGE: CounterKind = CounterKind::Charge;

/// "Equipped creature has "{1}, {T}, Tap Fishing Pole: ..."" ([CR 201.5a]): "the name refers
/// only to the specific object which is that first ability's source." The Pole is tapped as well
/// as the creature, so one that is tapped already can't pay.
///
/// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
pub const TAPS_ITS_GRANTER: &[Scenario] = &[
    Scenario::new("Fishing Pole is tapped to bait it and catches a Fish as the creature untaps")
        .battlefield(P0, &[POLE, BEAR, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(POLE, 2),
            Resolve,
            ME.activates_granted(BEAR, 0),
            ME.tapped(BEAR, 1),
            ME.tapped(POLE, 1),
            Resolve,
            ME.counters(POLE, BAIT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.counters(POLE, BAIT, 0),
            ME.controls("Fish Token", 1),
        ]),
    Scenario::new("A tapped Fishing Pole can't be tapped to pay")
        .permanents(
            P0,
            &[
                Permanent::new(POLE).tapped(),
                Permanent::new(BEAR),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .actions(&[
            ME.activates(POLE, 2),
            Resolve,
            ME.tapped(BEAR, 0),
            ME.can_activate(BEAR, false),
        ]),
    Scenario::new("Summoning sickness stops the creature's {T}")
        .permanents(
            P0,
            &[
                Permanent::new(POLE),
                Permanent::new(BEAR).sick(),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .actions(&[ME.activates(POLE, 2), Resolve, ME.can_activate(BEAR, false)]),
];

/// "Equipped creature has "{3}, {T}, Sacrifice Deconstruction Hammer: ..."" ([CR 701.21a]): "A
/// player can’t sacrifice something that isn’t a permanent, or something that’s a permanent they
/// don’t control." The Hammer is in the graveyard before the ability resolves.
///
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
pub const SACRIFICES_ITS_GRANTER: &[Scenario] = &[
    Scenario::new("Deconstruction Hammer is sacrificed to destroy an artifact")
        .battlefield(P0, &[HAMMER, BEAR, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.activates(HAMMER, 1),
            Resolve,
            ME.pt(BEAR, 3, 3),
            ME.activates_granted(BEAR, 0),
            ME.targets(THOPTER),
            ME.tapped(BEAR, 1),
            ME.tapped(ISLAND, 4),
            ME.has(Zone::Graveyard, HAMMER, 1),
            ME.pt(BEAR, 2, 2),
            Resolve,
            THEM.has(Zone::Graveyard, THOPTER, 1),
        ]),
    Scenario::new("Deconstruction Hammer aimed at itself is gone before the ability resolves")
        .battlefield(P0, &[HAMMER, BEAR, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.activates(HAMMER, 1),
            Resolve,
            ME.activates_granted(BEAR, 0),
            ME.targets(HAMMER),
            ME.has(Zone::Graveyard, HAMMER, 1),
            Resolve,
            ME.has(Zone::Graveyard, HAMMER, 1),
            THEM.controls(THOPTER, 1),
        ]),
    Scenario::new("A summoning-sick creature can't use Deconstruction Hammer")
        .permanents(
            P0,
            &[
                Permanent::new(HAMMER),
                Permanent::new(BEAR).sick(),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .actions(&[
            ME.activates(HAMMER, 1),
            Resolve,
            ME.can_activate(BEAR, false),
        ]),
    Scenario::new("Urza taps Deconstruction Hammer for mana before it is sacrificed")
        .interaction(&[URZA])
        // Equipping takes {1}, which leaves two sources of the {3} besides the Hammer.
        .battlefield(P0, &[HAMMER, BEAR, URZA, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.activates(HAMMER, 1),
            ME.targets(BEAR),
            // An Island pays to equip.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.activates_granted(BEAR, 0),
            ME.targets(THOPTER),
            // The two other Islands pay {2}, and Urza taps the Hammer for the third.
            ME.tapped(ISLAND, 3),
            ME.has(Zone::Graveyard, HAMMER, 1),
            Resolve,
            THEM.has(Zone::Graveyard, THOPTER, 1),
        ]),
    Scenario::new("Deconstruction Hammer can't also be sacrificed for the mana")
        .interaction(&[IRONWORKS])
        .battlefield(P0, &[HAMMER, BEAR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        // The free creature gives them something to do, so that they get priority.
        .hand(P0, &[IRONWORKS, THOPTER])
        .actions(&[
            ME.activates(HAMMER, 1),
            Resolve,
            ME.casts(IRONWORKS),
            Resolve,
            ME.tapped(ISLAND, 5),
            // The Ironworks pays {C}{C} for itself, and {C}{C} more only for the Hammer.
            ME.can_activate(BEAR, false),
        ]),
];

/// "{3}, {T}, Return this land to its owner's hand" ([CR 601.2h]): "The player pays the total
/// cost." The land is in its owner's hand before the ability resolves, so it is there whatever
/// the search finds.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub const RETURNS_ITSELF: &[Scenario] = &[
    Scenario::new("Maze's End returns to hand as a cost and finds a Gate")
        .interaction(&[names::IZZET_GUILDGATE])
        .battlefield(P0, &[MAZE, ISLAND, ISLAND, ISLAND])
        .library(P0, &[names::IZZET_GUILDGATE, ISLAND])
        .actions(&[
            ME.activates(MAZE, 2),
            ME.has(Zone::Hand, MAZE, 1),
            ME.controls(MAZE, 0),
            stack(1),
            Resolve,
            ME.picks_up_to(names::IZZET_GUILDGATE),
            ME.controls(names::IZZET_GUILDGATE, 1),
            ME.has(Zone::Hand, MAZE, 1),
        ]),
    Scenario::new("The tenth Gate that Maze's End finds wins the game")
        .interaction(&[
            names::AZORIUS_GUILDGATE,
            names::BOROS_GUILDGATE,
            names::DIMIR_GUILDGATE,
            names::GOLGARI_GUILDGATE,
            names::GRUUL_GUILDGATE,
            names::IZZET_GUILDGATE,
            names::ORZHOV_GUILDGATE,
            names::RAKDOS_GUILDGATE,
            names::SELESNYA_GUILDGATE,
            names::SIMIC_GUILDGATE,
        ])
        .battlefield(
            P0,
            &[
                MAZE,
                ISLAND,
                ISLAND,
                ISLAND,
                names::AZORIUS_GUILDGATE,
                names::BOROS_GUILDGATE,
                names::DIMIR_GUILDGATE,
                names::GOLGARI_GUILDGATE,
                names::GRUUL_GUILDGATE,
                names::ORZHOV_GUILDGATE,
                names::RAKDOS_GUILDGATE,
                names::SELESNYA_GUILDGATE,
                names::SIMIC_GUILDGATE,
            ],
        )
        .library(P0, &[names::IZZET_GUILDGATE, ISLAND])
        .actions(&[
            ME.activates(MAZE, 2),
            Resolve,
            ME.picks_up_to(names::IZZET_GUILDGATE),
            wins(ME),
        ]),
];

/// "{T}, Put a page counter on this artifact" ([CR 118.11]): "The actions performed when paying a
/// cost may be modified by effects." The counter is on the Tome before the ability is on the
/// stack, so the fourth one's trigger resolves first, and the card is still drawn. Doubling
/// Season doubles only the counters an effect puts.
///
/// [CR 118.11]: https://yawgatog.com/resources/magic-rules/#R11811
pub const COUNTERS_ON_ITSELF: &[Scenario] = &[
    Scenario::new("The fourth page counter exiles Mazemind Tome before its card is drawn")
        .permanents(
            P0,
            &[
                Permanent::new(TOME).counters(PAGE, 3),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(TOME, 1),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, TOME, 1),
            ME.life(24),
            ME.has(Zone::Hand, ISLAND, 0),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Doubling Season leaves a page counter that a cost puts alone")
        .interaction(&[SEASON])
        .battlefield(P0, &[TOME, SEASON, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(TOME, 1),
            ME.counters(TOME, PAGE, 1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
];

/// Quilled Greatwurm cast from its owner's graveyard for the counters.
const FROM_GRAVEYARD: Action = Action::Cast {
    player: P0,
    card: WURM,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};
const LAND: Permanent = Permanent::new(FOREST);

/// "By removing six counters from among creatures you control in addition to paying its other
/// costs": counters of every kind, and only of creatures its caster controls.
pub const ANY_KIND_AMONG: &[Scenario] = &[
    Scenario::new("Quilled Greatwurm's six counters come from two creatures")
        .graveyard(P0, &[WURM])
        .permanents(
            P0,
            &[
                Permanent::new(BEAR).counters(PLUS, 4),
                Permanent::new(THOPTER).counters(CHARGE, 4),
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ],
        )
        .permanents(P1, &[Permanent::new(BEAR).counters(PLUS, 6)])
        .actions(&[
            FROM_GRAVEYARD,
            ME.picks(BEAR),
            ME.picks(BEAR),
            ME.picks(BEAR),
            ME.picks(THOPTER),
            ME.picks(THOPTER),
            ME.picks(THOPTER),
            ME.counters(BEAR, PLUS, 1),
            ME.counters(THOPTER, CHARGE, 1),
            THEM.counters(BEAR, PLUS, 6),
            Resolve,
            ME.controls(WURM, 1),
            ME.has(Zone::Graveyard, WURM, 0),
        ]),
    Scenario::new("A creature that its counters kept alive dies once the spell is cast")
        .interaction(&[names::WALKING_BALLISTA])
        .graveyard(P0, &[WURM])
        .permanents(
            P0,
            &[
                Permanent::new(names::WALKING_BALLISTA).counters(PLUS, 6),
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ],
        )
        .actions(&[
            FROM_GRAVEYARD,
            ME.has(Zone::Graveyard, names::WALKING_BALLISTA, 1),
            stack(1),
            Resolve,
            ME.controls(WURM, 1),
        ]),
];

/// "Whenever a creature you control deals combat damage during your turn, put that many +1/+1
/// counters on it" ([CR 510.2]): "all combat damage that's been assigned is dealt
/// simultaneously." What a creature with trample deals to its blocker and to the player is one
/// total, and damage dealt while blocking on another player's turn gives nothing.
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
pub const COUNTERS_FOR_COMBAT_DAMAGE: &[Scenario] = &[
    Scenario::new("Quilled Greatwurm grows by the damage it deals to a blocker and a player")
        .battlefield(P0, &[WURM])
        .battlefield(P1, &[BEAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WURM),
            Action::choose(P1, DecisionKind::Blocker, BEAR),
            advance_to(1, TurnStep::PostcombatMain),
            ME.counters(WURM, PLUS, 7),
            THEM.life(15),
        ]),
    Scenario::new("Quilled Greatwurm gives nothing for damage on another player's turn")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WURM])
        .battlefield(P1, &[BEAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEAR),
            ME.chooses(DecisionKind::Blocker, WURM),
            advance_to(1, TurnStep::PostcombatMain),
            ME.counters(WURM, PLUS, 0),
            THEM.has(Zone::Graveyard, BEAR, 1),
        ]),
];

/// "Remove five +1/+1 counters from Ramos: Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}. Activate only once
/// each turn." ([CR 605.1a]) It is a mana ability with no {T}, so a tapped Ramos may activate it.
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
pub const FIVE_COUNTERS_FOR_MANA: &[Scenario] = &[
    Scenario::new("Ramos gets a counter for each of a spell's two colors")
        .battlefield(P0, &[RAMOS, FOREST, names::PLAINS])
        .hand(P0, &[props::GREEN_WHITE_CREATURE.card])
        .actions(&[
            ME.casts(props::GREEN_WHITE_CREATURE.card),
            Resolve,
            ME.counters(RAMOS, PLUS, 2),
        ]),
    Scenario::new("Ramos's five counters make two mana of each color")
        .permanents(P0, &[Permanent::new(RAMOS).counters(PLUS, 5)])
        .actions(&[
            ME.activates(RAMOS, 1),
            ME.counters(RAMOS, PLUS, 0),
            ME.mana(ManaColor::White, 2),
            ME.mana(ManaColor::Blue, 2),
            ME.mana(ManaColor::Black, 2),
            ME.mana(ManaColor::Red, 2),
            ME.mana(ManaColor::Green, 2),
        ]),
    Scenario::new("Ramos makes mana once each turn, whatever counters are left")
        .permanents(P0, &[Permanent::new(RAMOS).counters(PLUS, 10)])
        .actions(&[
            ME.activates(RAMOS, 1),
            ME.counters(RAMOS, PLUS, 5),
            ME.mana(ManaColor::White, 2),
            ME.can_activate(RAMOS, false),
        ]),
    Scenario::new("A tapped Ramos pays for a spell with five counters")
        .permanents(P0, &[Permanent::new(RAMOS).tapped().counters(PLUS, 5)])
        .hand(P0, &[props::GREEN_WHITE_CREATURE.card])
        .actions(&[
            // No generic mana, which each oracle would pay with a color of its own choice.
            ME.casts(props::GREEN_WHITE_CREATURE.card),
            ME.counters(RAMOS, PLUS, 0),
            Resolve,
            ME.counters(RAMOS, PLUS, 2),
            Resolve,
            ME.controls(props::GREEN_WHITE_CREATURE.card, 1),
        ]),
];

/// This module's scenarios by the card that has the cost, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (POLE, TAPS_ITS_GRANTER),
    (HAMMER, SACRIFICES_ITS_GRANTER),
    (MAZE, RETURNS_ITSELF),
    (TOME, COUNTERS_ON_ITSELF),
    (WURM, ANY_KIND_AMONG),
    (WURM, COUNTERS_FOR_COMBAT_DAMAGE),
    (RAMOS, FIVE_COUNTERS_FOR_MANA),
];
