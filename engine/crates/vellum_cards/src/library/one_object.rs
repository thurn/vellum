//! Scenarios for continuous effects on one object ([CR 613](https://yawgatog.com/resources/magic-rules/#R613)):
//! a name an effect sets, control given to another player, a base power alone, flashback a
//! static ability grants, and the abilities of the last chosen card.

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HONEST_WORK: &str = names::HONEST_WORK;
const JASMINE: &str = names::JASMINE_BOREAL;
const JEDIT: &str = names::JEDIT_OJANEN;
const ALLY_TOKEN: &str = "Ally Token";
const SPIRIT_TOKEN: &str = "Spirit Token";
const KOH: &str = names::KOH_THE_FACE_STEALER;
const WITH_SIX_SWAMPS: [&str; 8] = [
    names::SWAMP,
    names::SWAMP,
    names::SWAMP,
    names::SWAMP,
    names::SWAMP,
    names::SWAMP,
    names::ISLAND,
    names::ISLAND,
];

/// A name an effect sets is the only one the object has
/// ([CR 612.8](https://yawgatog.com/resources/magic-rules/#R6128)): "That object loses any
/// names it had and has only the specified name." Two legendary creatures one player controls
/// are both Humble Merchant, so the legend rule keeps one.
pub const SET_NAME: &[Scenario] =
    &[
        Scenario::new("Two legendary creatures given one name leave their controller with one")
            .interaction(&[JASMINE, JEDIT])
            .battlefield(P0, &[names::ISLAND, names::ISLAND])
            .hand(P0, &[HONEST_WORK, HONEST_WORK])
            .battlefield(P1, &[JASMINE, JEDIT])
            .actions(&[
                ME.casts(HONEST_WORK),
                ME.targets(JASMINE),
                Resolve,
                Resolve,
                THEM.pt(JASMINE, 1, 1),
                THEM.controls(JEDIT, 1),
                ME.casts(HONEST_WORK),
                ME.targets(JEDIT),
                Resolve,
                THEM.picks(JEDIT),
                THEM.controls(JEDIT, 1),
                THEM.controls(JASMINE, 0),
            ]),
    ];

/// A permanent put onto the battlefield with a name has only that one from the start
/// ([CR 612.8](https://yawgatog.com/resources/magic-rules/#R6128)): "That object loses any
/// names it had and has only the specified name." So the legend rule lets a player keep Princess
/// Yue beside the land named Moon that an earlier one returned as, but not two Moons.
pub const ENTERS_NAMED: &[Scenario] =
    &[
        Scenario::new("Princess Yue and Moon have different names, and two Moons are one too many")
            .interaction(&[names::SHOCK])
            .battlefield(
                P0,
                &[
                    names::PRINCESS_YUE,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .hand(P0, &[names::SHOCK, names::SHOCK, names::PRINCESS_YUE])
            .actions(&[
                ME.casts(names::SHOCK),
                ME.targets(names::PRINCESS_YUE),
                Resolve,
                Resolve,
                ME.casts(names::PRINCESS_YUE),
                Resolve,
                ME.controls(names::PRINCESS_YUE, 2),
                ME.casts(names::SHOCK),
                ME.targets(names::PRINCESS_YUE),
                Resolve,
                Resolve,
                ME.picks(names::PRINCESS_YUE),
                ME.controls(names::PRINCESS_YUE, 1),
                ME.creature(names::PRINCESS_YUE, false),
                ME.has(Zone::Graveyard, names::PRINCESS_YUE, 1),
                stack(0),
            ]),
    ];

/// A control-changing effect names the player who gains control
/// ([CR 613.1b](https://yawgatog.com/resources/magic-rules/#R6131b)): "Layer 2:
/// Control-changing effects are applied." The reflexive ability counts the land its controller
/// owns and no longer controls.
pub const GIVE_CONTROL: &[Scenario] = &[
    Scenario::new("Iroh gives an opponent a land and gets an Ally with a counter for it")
        .battlefield(P0, &[names::IROH_TEA_MASTER, names::ISLAND])
        .actions(&[
            ME.targets(names::ISLAND),
            Resolve,
            ME.yes(),
            THEM.controls(names::ISLAND, 1),
            ME.controls(names::ISLAND, 0),
            Resolve,
            ME.token_pt(ALLY_TOKEN, 2, 2),
        ]),
    Scenario::new("Iroh's controller keeps everything and gets no Ally")
        .battlefield(P0, &[names::IROH_TEA_MASTER, names::ISLAND])
        .actions(&[
            ME.targets(names::ISLAND),
            Resolve,
            ME.no(),
            ME.controls(names::ISLAND, 1),
            ME.controls(ALLY_TOKEN, 0),
        ]),
];

/// A base power alone is set in layer 7b
/// ([CR 613.4b](https://yawgatog.com/resources/magic-rules/#R6134b)): "Effects that set power
/// and/or toughness to a specific number or value are applied." The base toughness stays, and
/// a counter applies after it.
pub const BASE_POWER: &[Scenario] =
    &[
        Scenario::new("Turtle-Duck's base power is 4 and its counter still counts")
            .permanents(
                P0,
                &[
                    Permanent::new(names::TURTLE_DUCK).counters(CounterKind::PlusOne, 1),
                    Permanent::new(names::FOREST),
                    Permanent::new(names::FOREST),
                    Permanent::new(names::FOREST),
                ],
            )
            .library(P0, &[names::FOREST; 3])
            .library(P1, &[names::FOREST; 3])
            .actions(&[
                ME.pt(names::TURTLE_DUCK, 1, 5),
                ME.activates(names::TURTLE_DUCK, 0),
                Resolve,
                ME.pt(names::TURTLE_DUCK, 5, 5),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.pt(names::TURTLE_DUCK, 1, 5),
            ]),
    ];

/// Flashback a static ability grants
/// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "'Flashback [cost]'
/// means 'You may cast this card from your graveyard if the resulting spell is an instant or
/// sorcery spell by paying [cost] rather than paying its mana cost' and 'If the flashback cost
/// was paid, exile this card instead of putting it anywhere else any time it would leave the
/// stack.'"
pub const GRANTED_FLASHBACK: &[Scenario] = &[
    Scenario::new("A sorcery card is cast from the graveyard for its mana cost, then exiled")
        .interaction(&[names::DIVINATION])
        .battlefield(
            P0,
            &[
                names::IROH_GRAND_LOTUS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .graveyard(P0, &[names::DIVINATION])
        .library(P0, &[names::FOREST; 4])
        .actions(&[
            ME.casts(names::DIVINATION),
            ME.tapped(names::ISLAND, 3),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 2),
            ME.has(Zone::Exile, names::DIVINATION, 1),
        ]),
    Scenario::new("A Lesson card is cast from the graveyard for one mana, then exiled")
        .interaction(&[names::INTRODUCTION_TO_PROPHECY])
        .battlefield(P0, &[names::IROH_GRAND_LOTUS, names::ISLAND, names::ISLAND])
        .graveyard(P0, &[names::INTRODUCTION_TO_PROPHECY])
        .library(P0, &[names::MOUNTAIN, names::FOREST, names::PLAINS])
        .actions(&[
            ME.casts(names::INTRODUCTION_TO_PROPHECY),
            ME.tapped(names::ISLAND, 1),
            Resolve,
            ME.picks_up_to(names::MOUNTAIN),
            ME.done_picking(),
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has(Zone::Exile, names::INTRODUCTION_TO_PROPHECY, 1),
        ]),
];

/// An ability refers to the card last chosen for its object, whose activated and triggered
/// abilities the object then has as its own
/// ([CR 201.5](https://yawgatog.com/resources/magic-rules/#R2015)): "Text that refers to the
/// object it’s on by name means just that particular object".
pub const LAST_CHOSEN_CARD: &[Scenario] = &[
    Scenario::new("Koh gains life for a creature with the chosen card's triggered ability")
        .interaction(&[names::SOUL_WARDEN])
        .battlefield(P0, &WITH_SIX_SWAMPS)
        .battlefield(P1, &[names::SOUL_WARDEN])
        .hand(P0, &[KOH, props::VANILLA.card])
        .actions(&[
            ME.casts(KOH),
            Resolve,
            ME.target_count(1),
            // Soul Warden's trigger for Koh, then Koh's.
            Resolve,
            THEM.life(21),
            Resolve,
            ME.has(Zone::Exile, names::SOUL_WARDEN, 0),
            THEM.has(Zone::Exile, names::SOUL_WARDEN, 1),
            ME.activates(KOH, 2),
            ME.life(19),
            Resolve,
            ME.casts(props::VANILLA.card),
            Resolve,
            Resolve,
            ME.life(20),
            THEM.life(21),
        ]),
    Scenario::new("A later choice replaces the abilities of the card chosen before")
        .interaction(&[names::SOUL_WARDEN, names::DOOMED_TRAVELER, names::MURDER])
        .permanents(P0, &[Permanent::new(KOH)])
        .battlefield(P0, &WITH_SIX_SWAMPS)
        .battlefield(P1, &[names::SOUL_WARDEN, names::DOOMED_TRAVELER])
        .hand(P0, &[names::MURDER, names::MURDER, props::VANILLA.card])
        .actions(&[
            ME.casts(names::MURDER),
            ME.targets(names::SOUL_WARDEN),
            Resolve,
            Resolve,
            ME.yes(),
            ME.casts(names::MURDER),
            ME.targets(names::DOOMED_TRAVELER),
            Resolve,
            // The Traveler's own trigger, then Koh's.
            Resolve,
            Resolve,
            ME.yes(),
            ME.activates(KOH, 2),
            Resolve,
            ME.picks(names::SOUL_WARDEN),
            ME.activates(KOH, 2),
            Resolve,
            ME.picks(names::DOOMED_TRAVELER),
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Koh activates the chosen card's ability as its own")
        .interaction(&[names::PRODIGAL_SORCERER])
        .permanents(
            P0,
            &[Permanent::new(KOH).exiled_with(&[names::PRODIGAL_SORCERER])],
        )
        .actions(&[
            ME.activates(KOH, 2),
            Resolve,
            ME.activates_lent(KOH, 0, 0),
            ME.targets_player(THEM),
            ME.tapped(KOH, 1),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Koh's own death triggers the chosen card's dies ability")
        .interaction(&[names::DOOMED_TRAVELER, names::MURDER])
        .permanents(P0, &[Permanent::new(KOH)])
        .battlefield(P0, &WITH_SIX_SWAMPS)
        .battlefield(P1, &[names::DOOMED_TRAVELER])
        .hand(P0, &[names::MURDER, names::MURDER])
        .actions(&[
            ME.casts(names::MURDER),
            ME.targets(names::DOOMED_TRAVELER),
            Resolve,
            // The Traveler's own trigger, then Koh's.
            Resolve,
            THEM.controls(SPIRIT_TOKEN, 1),
            Resolve,
            ME.yes(),
            ME.activates(KOH, 2),
            Resolve,
            ME.casts(names::MURDER),
            ME.targets(KOH),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, KOH, 1),
            ME.controls(SPIRIT_TOKEN, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::HONEST_WORK, SET_NAME),
    (names::PRINCESS_YUE, ENTERS_NAMED),
    (names::IROH_TEA_MASTER, GIVE_CONTROL),
    (names::TURTLE_DUCK, BASE_POWER),
    (names::IROH_GRAND_LOTUS, GRANTED_FLASHBACK),
    (names::KOH_THE_FACE_STEALER, LAST_CHOSEN_CARD),
];
