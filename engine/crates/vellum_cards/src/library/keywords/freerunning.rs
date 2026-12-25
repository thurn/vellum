//! Scenarios for freerunning.
//!
//! [CR 702.173a](https://yawgatog.com/resources/magic-rules/#R702173a): "“Freerunning [cost]”
//! means “You may pay [cost] rather than pay this spell’s mana cost if a player was dealt combat
//! damage this turn by a creature that, at the time it dealt that damage, was an Assassin
//! creature or a commander under your control.”"

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, wins};

use crate::names;

const VISION: &str = names::EAGLE_VISION;
/// A 1/2 Human Assassin.
const VETERAN: &str = names::HOOKBLADE_VETERAN;
const BOLT: &str = names::LIGHTNING_BOLT;
const ESCAPE: &str = names::ESCAPE_DETECTION;
const EZIO: &str = names::EZIO_AUDITORE_DA_FIRENZE;
const ACHILLES: &str = names::ACHILLES_DAVENPORT;
const HEADQUARTERS: &str = names::BROTHERHOOD_HEADQUARTERS;
const JACOB: &str = names::JACOB_FRYE;
const VIEWPOINT: &str = names::VIEWPOINT_SYNCHRONIZATION;
/// Ezio with the lands that pay {W}{U}{B}{R}{G}.
const EZIO_AND_FIVE_COLORS: &[&str] = &[
    EZIO,
    names::PLAINS,
    names::ISLAND,
    names::SWAMP,
    names::MOUNTAIN,
    names::FOREST,
];
/// A blue 1/1.
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;

/// "You may cast this spell for its freerunning cost if you dealt combat damage to a player this
/// turn with an Assassin or commander."
pub const AFTER_DAMAGE: &[Scenario] = &[
    // Eagle Vision's mana cost is {4}{U}, which the two Islands can't pay.
    Scenario::new("a spell is cast for its freerunning cost after the Assassin has died")
        .interaction(&[VETERAN, BOLT])
        .battlefield(
            P0,
            &[VETERAN, names::ISLAND, names::ISLAND, names::MOUNTAIN],
        )
        .hand(P0, &[VISION, BOLT])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VETERAN),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.casts(BOLT),
            ME.targets(VETERAN),
            Resolve,
            ME.has(Zone::Graveyard, VETERAN, 1),
            Action::Cast {
                player: P0,
                card: VISION,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.has(Zone::Graveyard, VISION, 1),
            ME.has(Zone::Hand, names::ISLAND, 3),
            ME.tapped(names::ISLAND, 2),
        ]),
];

/// Casts `card` for the cost `costs` names.
const fn casts(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Escape Detection's "Freerunning—Return a blue creature you control to its owner's hand."
pub const PAID_WITH_A_CREATURE: &[Scenario] = &[
    // P0 has no mana at all. The veteran is blue too, so the player picks which one returns.
    Scenario::new("a spell is cast by returning a blue creature for its freerunning cost")
        .interaction(&[VETERAN])
        .battlefield(P0, &[VETERAN, MERFOLK, names::GRIZZLY_BEARS])
        .battlefield(P1, &[names::HILL_GIANT])
        .hand(P0, &[ESCAPE])
        .library(P0, &[names::ISLAND; 2])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VETERAN),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            casts(ESCAPE, Castings::only(0)),
            ME.targets(names::HILL_GIANT),
            ME.picks(MERFOLK),
            Resolve,
            ME.has(Zone::Hand, MERFOLK, 1),
            ME.controls(names::GRIZZLY_BEARS, 1),
            THEM.has(Zone::Hand, names::HILL_GIANT, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    // CR 608.2b: "If all its targets, for every instance of the word “target,” are now illegal, the
    // spell or ability doesn’t resolve." So no card is drawn.
    Scenario::new("the creature returned for a freerunning cost may be the spell's target")
        .interaction(&[VETERAN])
        .battlefield(P0, &[VETERAN, MERFOLK])
        .hand(P0, &[ESCAPE])
        .library(P0, &[names::ISLAND; 2])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VETERAN),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            casts(ESCAPE, Castings::only(0)),
            ME.targets(MERFOLK),
            ME.picks(MERFOLK),
            Resolve,
            ME.has(Zone::Hand, MERFOLK, 1),
            ME.has(Zone::Graveyard, ESCAPE, 1),
            ME.has(Zone::Hand, names::ISLAND, 0),
        ]),
];

/// Ezio Auditore da Firenze's "Assassin spells you cast have freerunning {B}{B}."
pub const GIVEN: &[Scenario] = &[
    // Achilles Davenport costs {2}{U}{B} and prints freerunning {U}{B}: the Swamps pay neither.
    Scenario::new("a spell with freerunning is cast for the freerunning another card gives it")
        .interaction(&[VETERAN, ACHILLES])
        .battlefield(P0, &[EZIO, VETERAN, names::SWAMP, names::SWAMP])
        .hand(P0, &[ACHILLES])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VETERAN),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            casts(ACHILLES, Castings::NONE.with_keyed(0)),
            Resolve,
            ME.controls(ACHILLES, 1),
            ME.tapped(names::SWAMP, 2),
        ]),
    // "You may pay {W}{U}{B}{R}{G} if that player has 10 or less life": 13 less 3 is 10.
    Scenario::new("a player at 10 life after the damage loses the game once the mana is paid")
        .life(P1, 13)
        .battlefield(P0, EZIO_AND_FIVE_COLORS)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(EZIO),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(10),
            Resolve,
            ME.yes(),
            Resolve,
            wins(ME),
        ]),
    Scenario::new("a player at 11 life after the damage is not asked about")
        .life(P1, 14)
        .battlefield(P0, EZIO_AND_FIVE_COLORS)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(EZIO),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(11),
            Resolve,
            ME.tapped(names::PLAINS, 0),
        ]),
];

/// Brotherhood Headquarters' "Spend this mana only to cast an Assassin spell or a spell that has
/// freerunning".
pub const PAID_WITH_ITS_MANA: &[Scenario] = &[
    // The ruling: "even if you're not paying that spell's freerunning cost".
    Scenario::new("mana for spells that have freerunning pays such a spell's mana cost")
        .interaction(&[VISION])
        .battlefield(
            P0,
            &[
                HEADQUARTERS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[VISION])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(VISION),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 3),
            ME.tapped(HEADQUARTERS, 1),
        ]),
];

/// Jacob Frye's "exile up to one target Assassin card or card with freerunning from your
/// graveyard. If you do, copy it. You may cast the copy."
pub const COPIED: &[Scenario] = &[
    // The two Islands pay the copy's freerunning cost and not its mana cost.
    Scenario::new("a card with freerunning is copied and the copy is cast for it")
        .interaction(&[VISION, VETERAN])
        .battlefield(P0, &[JACOB, names::ISLAND, names::ISLAND])
        .graveyard(P0, &[VISION, VETERAN, names::GRIZZLY_BEARS])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(JACOB),
            ME.target_count(1),
            ME.targets(VISION),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, VISION),
            Resolve,
            ME.has(Zone::Exile, VISION, 1),
            ME.has(Zone::Hand, names::ISLAND, 3),
            ME.tapped(names::ISLAND, 2),
        ]),
    Scenario::new("the copy of a card with freerunning may be cast for its mana cost")
        .interaction(&[VISION, VETERAN])
        .battlefield(
            P0,
            &[
                JACOB,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .graveyard(P0, &[VISION, VETERAN, names::GRIZZLY_BEARS])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(JACOB),
            ME.target_count(1),
            ME.targets(VISION),
            Resolve,
            ME.answers(
                DecisionKind::CastOffer,
                Pick::Cast {
                    card: VISION,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE,
                },
            ),
            Resolve,
            ME.has(Zone::Exile, VISION, 1),
            ME.has(Zone::Hand, names::ISLAND, 3),
            ME.tapped(names::ISLAND, 5),
        ]),
];

/// Viewpoint Synchronization's "Put two of them onto the battlefield tapped and the other into
/// your hand, then shuffle."
pub const TWO_AND_ONE: &[Scenario] = &[
    Scenario::new("a search for three lands puts two onto the battlefield and one into the hand")
        .battlefield(P0, &[names::FOREST; 5])
        .hand(P0, &[VIEWPOINT])
        .library(
            P0,
            &[
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::GRIZZLY_BEARS,
            ],
        )
        .actions(&[
            ME.casts(VIEWPOINT),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.picks_up_to(names::ISLAND),
            ME.picks_up_to(names::SWAMP),
            ME.picks(names::PLAINS),
            ME.picks(names::SWAMP),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::SWAMP, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("a search that finds two of three lands puts both onto the battlefield")
        .battlefield(P0, &[names::FOREST; 5])
        .hand(P0, &[VIEWPOINT])
        .library(P0, &[names::PLAINS, names::ISLAND, names::GRIZZLY_BEARS])
        .actions(&[
            ME.casts(VIEWPOINT),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.picks_up_to(names::ISLAND),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::ISLAND, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VISION, AFTER_DAMAGE),
    (ESCAPE, PAID_WITH_A_CREATURE),
    (EZIO, GIVEN),
    (HEADQUARTERS, PAID_WITH_ITS_MANA),
    (JACOB, COPIED),
    (VIEWPOINT, TWO_AND_ONE),
];
