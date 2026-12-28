//! A rule that lets a player pay 2 life for each mana symbol of a color in the costs they pay, as
//! K'rrik, Son of Yawgmoth's "For each {B} in a cost, you may pay 2 life rather than pay that
//! mana." makes one. Each kind of cost has a scenario: a spell's, an activated ability's, one
//! that a resolving ability asks for, a special action's and a mana ability's.
//!
//! See [CR 107.4f]: "A Phyrexian mana symbol represents a cost that can be paid either with one
//! mana of its color or by paying 2 life."
//!
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f

use vellum_card::{Colors, CounterKind, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

mod paid_for_mana;
use paid_for_mana::{BLOOMSAGE, CHANNEL, PAYMENTS, PREPARED_SPELL, PREPARING};

const KRRIK: &str = names::KRRIK_SON_OF_YAWGMOTH;
const SWAMP: &str = names::SWAMP;
const RATS: &str = names::CRYPT_RATS;
const FEEDING: &str = names::CRUEL_FEEDING;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const FBLTHP: &str = names::FBLTHP_LOST_ON_THE_RANGE;
const RITUAL: &str = names::DARK_RITUAL;
const SHADE: &str = names::DREAD_SHADE;
const DISMEMBER: &str = names::DISMEMBER;
const CACKLER: &str = names::RAKDOS_CACKLER;
const DEFIBRILLATE: &str = names::DEFIBRILLATING_CURRENT;
const GRAVES: &str = names::UNMAKE_THE_GRAVES;
const HOGAAK: &str = names::HOGAAK_ARISEN_NECROPOLIS;
const TRINISPHERE: &str = names::TRINISPHERE;
const ATTRITION: &str = names::ATTRITION;
const PUSH: &str = names::FATAL_PUSH;
const SPELLBOMB: &str = names::NIHIL_SPELLBOMB;
const BOND_KIN: &str = names::KRUMAR_BOND_KIN;
const HEATH: &str = names::FETID_HEATH;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::GIANT_SPIDER;

/// How many symbols `ME` pays with life.
const fn paying_life_for(symbols: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: symbols })
}

/// The morph cost, chosen beside the mana cost that a card put face down by an effect also has.
const MORPH_COST: Action = ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 1 });

/// The mana cost of a spell, whichever symbols of the color it has.
const SPELLS: &[Scenario] = &[
    // The cast trigger resolves before the spell, which is still black.
    Scenario::new("K'rrik casts Dark Ritual for 2 life with no lands and grows")
        .interaction(&[RITUAL])
        .battlefield(P0, &[KRRIK])
        .hand(P0, &[RITUAL])
        .actions(&[
            ME.casts(RITUAL),
            ME.life(18),
            stack(2),
            Resolve,
            ME.pt(KRRIK, 3, 3),
            Resolve,
            ME.mana(ManaColor::Black, 3),
        ]),
    Scenario::new("K'rrik pays for two of Dread Shade's three symbols with life")
        .interaction(&[SHADE])
        .battlefield(P0, &[KRRIK, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[SHADE])
        .actions(&[
            ME.casts(SHADE),
            paying_life_for(2),
            ME.life(16),
            ME.tapped(SWAMP, 1),
            Resolve,
            ME.counters(KRRIK, CounterKind::PlusOne, 1),
            Resolve,
            ME.controls(SHADE, 1),
        ]),
    Scenario::new("K'rrik leaves Dread Shade to be paid with mana alone")
        .interaction(&[SHADE])
        .battlefield(P0, &[KRRIK, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[SHADE])
        .actions(&[
            ME.casts(SHADE),
            paying_life_for(0),
            ME.life(20),
            ME.tapped(SWAMP, 3),
        ]),
    // One question covers both ways to pay life for a Phyrexian symbol.
    Scenario::new("K'rrik and Dismember pay for one Phyrexian symbol with life")
        .interaction(&[DISMEMBER])
        .battlefield(P0, &[KRRIK, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[GIANT])
        .hand(P0, &[DISMEMBER])
        .actions(&[
            ME.casts(DISMEMBER),
            ME.targets(GIANT),
            paying_life_for(1),
            ME.life(18),
            ME.tapped(SWAMP, 2),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    // Ruling: "If you choose to pay {B} this way, K'rrik's ability allows you to pay life rather
    // than pay that mana."
    Scenario::new("K'rrik pays for a hybrid symbol with a black half with life")
        .interaction(&[CACKLER])
        .battlefield(P0, &[KRRIK])
        .hand(P0, &[CACKLER])
        .actions(&[
            ME.casts(CACKLER),
            ME.life(18),
            ME.counters(KRRIK, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("K'rrik pays 2 life for {2/B} and lands pay for the other symbols")
        .interaction(&[DEFIBRILLATE])
        .battlefield(P0, &[KRRIK, PLAINS, FOREST, FOREST])
        .battlefield(P1, &[GIANT])
        .hand(P0, &[DEFIBRILLATE])
        .actions(&[
            ME.casts(DEFIBRILLATE),
            ME.targets(GIANT),
            ME.tapped(PLAINS, 1),
            ME.tapped(FOREST, 2),
            // The spell has resolved, and gained the 2 life back.
            ME.life(20),
            THEM.has(Zone::Graveyard, GIANT, 1),
            ME.counters(KRRIK, CounterKind::PlusOne, 1),
        ]),
    // The minimum applies to the total cost {2}{B}, which the life then pays part of.
    Scenario::new("K'rrik pays 2 life of Dark Ritual's cost under Trinisphere")
        .interaction(&[RITUAL, TRINISPHERE])
        .battlefield(P0, &[KRRIK, TRINISPHERE, FOREST, FOREST])
        .hand(P0, &[RITUAL])
        .actions(&[ME.casts(RITUAL), ME.life(18), ME.tapped(FOREST, 2)]),
];

/// The other things that pay for a spell pay for what the life leaves.
const BESIDE_OBJECTS: &[Scenario] = &[
    Scenario::new("K'rrik pays life beside the creatures that convoke Unmake the Graves")
        .interaction(&[GRAVES])
        .permanents(P0, &[Permanent::new(KRRIK).tapped()])
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .graveyard(P0, &[GIANT, BEARS])
        .hand(P0, &[GRAVES])
        .actions(&[
            ME.casts(GRAVES),
            ME.target_count(1),
            ME.targets(GIANT),
            ME.life(18),
            ME.tapped(BEARS, 1),
        ]),
    // No mana may be spent on it, and life is no mana.
    Scenario::new("K'rrik pays 4 life for Hogaak's hybrid symbols and delve pays the rest")
        .interaction(&[HOGAAK])
        .permanents(P0, &[Permanent::new(KRRIK).tapped()])
        .graveyard(P0, &[SWAMP; 5])
        .hand(P0, &[HOGAAK])
        .actions(&[
            ME.casts(HOGAAK),
            ME.life(16),
            ME.has(Zone::Exile, SWAMP, 5),
            Resolve,
            Resolve,
            ME.controls(HOGAAK, 1),
        ]),
];

/// Costs that are no spell's.
const OTHER_COSTS: &[Scenario] = &[
    Scenario::new("K'rrik pays 2 life for the {B} of Attrition's ability")
        .interaction(&[ATTRITION])
        .battlefield(P0, &[KRRIK, ATTRITION, BEARS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.activates(ATTRITION, 0),
            ME.targets(GIANT),
            ME.picks(BEARS),
            ME.life(18),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    // How the cost is paid is settled before any of it is, so the rule may leave as it is paid.
    Scenario::new("K'rrik's life pays for the ability that K'rrik is sacrificed to")
        .interaction(&[ATTRITION])
        .battlefield(P0, &[KRRIK, ATTRITION])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.activates(ATTRITION, 0),
            ME.life(18),
            ME.has(Zone::Graveyard, KRRIK, 1),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("K'rrik pays 2 life for the {B} a resolving ability asks for")
        .interaction(&[SPELLBOMB])
        .battlefield(P0, &[KRRIK, SPELLBOMB, SWAMP])
        .library(P0, &[BEARS, FOREST])
        .actions(&[
            ME.activates(SPELLBOMB, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            paying_life_for(1),
            ME.life(18),
            ME.tapped(SWAMP, 0),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    // Ruling: "including the mana costs of spells, activation costs, and even costs for special
    // actions (such as morph)."
    Scenario::new("K'rrik pays 2 life of Krumar Bond-Kin's morph cost")
        .interaction(&[BOND_KIN])
        .battlefield(P0, &[KRRIK, FOREST, FOREST, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(BOND_KIN).face_down()])
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: BOND_KIN,
            },
            MORPH_COST,
            ME.life(18),
            ME.tapped(FOREST, 4),
            ME.face_down(BOND_KIN, 0),
        ]),
    Scenario::new("K'rrik leaves Krumar Bond-Kin's morph cost to five lands")
        .interaction(&[BOND_KIN])
        .battlefield(P0, &[KRRIK, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .permanents(P0, &[Permanent::new(BOND_KIN).face_down()])
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: BOND_KIN,
            },
            MORPH_COST,
            paying_life_for(0),
            ME.life(20),
            ME.tapped(SWAMP, 5),
            ME.face_down(BOND_KIN, 0),
        ]),
    // The plot ability that Fblthp gives the top card of a library costs its mana cost.
    Scenario::new("K'rrik plots Dark Ritual from the top of a library for 2 life")
        .interaction(&[FBLTHP, RITUAL])
        .battlefield(P0, &[KRRIK, FBLTHP])
        .library(P0, &[RITUAL, SWAMP])
        .actions(&[
            ME.plots_top(RITUAL),
            ME.life(18),
            ME.has(Zone::Exile, RITUAL, 1),
        ]),
];

/// The price of a mana ability activated at priority: {W/B} of a filter land.
const MANA_PRICE: &[Scenario] =
    &[
        Scenario::new("K'rrik pays 2 life for the {W/B} that Fetid Heath's mana ability costs")
            .interaction(&[HEATH])
            .battlefield(P0, &[KRRIK, HEATH])
            .actions(&[
                ME.activates(HEATH, 1),
                ME.life(18),
                ME.chooses_color(Colors::BLACK),
                ME.chooses_color(Colors::BLACK),
                ME.mana(ManaColor::Black, 2),
                ME.tapped(HEATH, 1),
            ]),
    ];

/// The rule is its controller's, on every turn.
const WHOSE: &[Scenario] = &[
    Scenario::new("K'rrik pays life on another player's turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[PUSH])
        .battlefield(P0, &[KRRIK, SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[PUSH])
        .actions(&[
            ME.casts(PUSH),
            ME.targets(BEARS),
            paying_life_for(1),
            ME.life(18),
            ME.tapped(SWAMP, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.counters(KRRIK, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("K'rrik neither pays for nor grows with an opponent's black spell")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[SHADE])
        .battlefield(P0, &[KRRIK])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[SHADE])
        .actions(&[
            THEM.casts(SHADE),
            Resolve,
            THEM.controls(SHADE, 1),
            THEM.tapped(SWAMP, 3),
            THEM.life(20),
            ME.counters(KRRIK, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("K'rrik does not grow with a green spell")
        .battlefield(P0, &[KRRIK, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(KRRIK, CounterKind::PlusOne, 0),
        ]),
];

/// The {B} that a further target of a strive spell would add, before that target is chosen.
const STRIVE: &[Scenario] =
    &[
        Scenario::new("K'rrik pays life for the {B} that a second target adds to Cruel Feeding")
            .interaction(&[FEEDING])
            .battlefield(P0, &[KRRIK, BEARS, ISLAND, ISLAND])
            .hand(P0, &[FEEDING])
            .actions(&[
                ME.casts(FEEDING),
                ME.target_count(2),
                // After K'rrik, the Bears are the only creature left to target.
                ME.targets(KRRIK),
                ME.life(16),
                ME.tapped(ISLAND, 2),
                Resolve,
                Resolve,
                ME.pt(BEARS, 3, 2),
            ]),
    ];

/// "Spend only black mana on X." An {X} is generic mana, so K'rrik's ability about {B} says nothing of
/// it, though only black mana pays for it.
const RESTRICTED_X: &[Scenario] =
    &[
        Scenario::new("K'rrik does not let life pay for the X of Crypt Rats")
            .interaction(&[RATS])
            .battlefield(P0, &[KRRIK, RATS, SWAMP, SWAMP])
            .actions(&[
                ME.activates(RATS, 0),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.tapped(SWAMP, 2),
                ME.life(20),
            ]),
    ];

/// This module's scenarios by the card that has the rule, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KRRIK, SPELLS),
    (KRRIK, BESIDE_OBJECTS),
    (KRRIK, OTHER_COSTS),
    (KRRIK, MANA_PRICE),
    (KRRIK, WHOSE),
    (KRRIK, RESTRICTED_X),
    (KRRIK, STRIVE),
    (CHANNEL, PAYMENTS),
    (BLOOMSAGE, PREPARED_SPELL),
    (BLOOMSAGE, PREPARING),
];
