//! Scenarios for the costs of activated abilities: the untap symbol, milling as a cost, cycling,
//! and a static ability that makes other sources' activated abilities cost less: a cost
//! reduction in the total cost of each activation
//! ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)): "The total cost is the
//! mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
//! cost increases, and minus all cost reductions."

use vellum_engine::card::ManaColor;
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const POWER: &str = names::POWER_ARTIFACT;
const TOME: &str = names::JAYEMDAE_TOME;
const MILLSTONE: &str = names::MILLSTONE;
const PRISM: &str = names::CELESTIAL_PRISM;
const BEARS: &str = props::GREEN_CREATURE.card;
const AGATHA: &str = names::AGATHA_OF_THE_VILE_CAULDRON;
const CORALSMITH: &str = names::MERFOLK_CORALSMITH;
const HELLKITE: &str = names::STEEL_HELLKITE;
const MERFOLK: &str = names::MINDSPRING_MERFOLK;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Power Artifact's reduction of what the enchanted artifact's activated abilities cost, its
/// floor of one mana, and its reduction of a mana ability's cost.
pub const SCENARIOS: &[Scenario] = &[
    // Power Artifact takes {2} off the {4} that Jayemdae Tome's ability costs, so two of P0's
    // Islands pay for it, and all four are tapped once Power Artifact's own {U}{U} is paid.
    Scenario::new("Power Artifact makes the enchanted artifact's ability cost {2} less")
        .interaction(&[TOME])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                TOME,
            ],
        )
        .hand(P0, &[POWER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(POWER),
            Resolve,
            ME.activates(TOME, 0),
            Resolve,
            ME.tapped(names::ISLAND, 4),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    // The floor: Millstone's {2} less {2} would be nothing, and Power Artifact leaves {1}. P1's
    // Power Artifact on P0's Millstone reduces the cost of P0's activation on P0's next turn:
    // the reduction is of the enchanted artifact's abilities, whoever activates them.
    Scenario::new("Power Artifact can't reduce an ability's cost to less than one mana")
        .interaction(&[MILLSTONE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, MILLSTONE])
        .hand(P0, &[names::ISLAND])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[POWER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            THEM.casts(POWER),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(MILLSTONE, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, names::ISLAND, 2),
            // The Island in P0's hand keeps P0's priority a decision once the ability resolves.
            ME.tapped(names::ISLAND, 1),
        ]),
    // A mana ability costs less too: Celestial Prism's "{2}, {T}: Add one mana of any color."
    // costs {1} under Power Artifact, so P0's last two Islands pay for the Prism's {G} and the
    // {1} of a green creature's {1}{G}. Without the reduction, the Prism's {2} would take both.
    Scenario::new("Power Artifact makes the enchanted artifact's mana ability cost less")
        .interaction(&[PRISM])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                PRISM,
            ],
        )
        .hand(P0, &[POWER, BEARS])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(POWER),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.has(Zone::Battlefield, BEARS, 1),
            ME.tapped(names::ISLAND, 4),
            ME.tapped(PRISM, 1),
        ]),
];

/// Agatha of the Vile Cauldron's "Activated abilities of creatures you control cost {X} less to
/// activate, where X is Agatha's power. This effect can't reduce the mana in that cost to less
/// than one mana."
pub const LESS_BY_POWER: &[Scenario] = &[
    Scenario::new("Agatha's own ability costs {1} less while her power is 1")
        .battlefield(
            P0,
            &[AGATHA, BEARS, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN],
        )
        .actions(&[
            ME.activates(AGATHA, 1),
            ME.tapped(FOREST, 3),
            ME.tapped(MOUNTAIN, 2),
            Resolve,
            ME.pt(AGATHA, 1, 1),
            ME.pt(BEARS, 3, 3),
        ]),
    // The reduction reads her power as it is now, counters and all.
    Scenario::new("Agatha's ability costs {3} less while her power is 3")
        .battlefield(P0, &[BEARS, FOREST, FOREST, MOUNTAIN])
        .permanents(P0, STRONG)
        .actions(&[
            ME.activates(AGATHA, 1),
            ME.tapped(FOREST, 2),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("Agatha leaves one mana in the cost of a creature's {1} ability")
        .interaction(&[CORALSMITH])
        .battlefield(P0, &[CORALSMITH, ISLAND, ISLAND])
        .permanents(P0, STRONG)
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.activates(CORALSMITH, 0),
            ME.tapped(ISLAND, 1),
            Resolve,
            ME.pt(CORALSMITH, 3, 2),
        ]),
    // An X of 2 costs {U}{U} and one more mana, where the printed cost is {2}{U}{U}.
    Scenario::new("Agatha's reduction takes from the mana of X")
        .interaction(&[MERFOLK])
        .battlefield(P0, &[AGATHA, MERFOLK, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(MERFOLK, 0),
            ME.x(2),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
        ]),
    // {X} with an X of 3 is three mana, of which her power of 3 leaves one.
    Scenario::new("Agatha leaves one mana in a cost that is X alone")
        .interaction(&[HELLKITE])
        .battlefield(P0, &[HELLKITE, ISLAND, ISLAND])
        .permanents(P0, STRONG)
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.activates(HELLKITE, 1),
            ME.x(3),
            ME.tapped(ISLAND, 1),
            Resolve,
        ]),
    Scenario::new("Agatha doesn't make an artifact's ability cost less")
        .interaction(&[TOME])
        .battlefield(P0, &[AGATHA, TOME, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(TOME, false)]),
    Scenario::new("Agatha doesn't make an opponent's creature's ability cost less")
        .interaction(&[HELLKITE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AGATHA])
        .battlefield(P1, &[HELLKITE, ISLAND])
        .hand(P1, &[ISLAND])
        .actions(&[
            THEM.can_activate(HELLKITE, true),
            THEM.activates(HELLKITE, 1),
            THEM.x(1),
        ]),
];

/// Agatha of the Vile Cauldron with a power of 3.
const STRONG: &[Permanent] = &[Permanent::new(AGATHA).counters(CounterKind::PlusOne, 2)];

/// [CR 702.29a] “Cycling [cost]” means “[Cost], Discard this card: Draw a card.”
///
/// [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
pub const CYCLING: &[Scenario] = &[Scenario::new("Cycling Spara's Headquarters")
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::PLAINS; 3])
    .hand(P0, &[names::SPARAS_HEADQUARTERS])
    .actions(&[
        ME.activates(names::SPARAS_HEADQUARTERS, 4),
        stack(1),
        ME.has_cards(Zone::Hand, 0),
        ME.has(Zone::Graveyard, names::SPARAS_HEADQUARTERS, 1),
        ME.tapped(names::PLAINS, 3),
        Resolve,
        ME.has(Zone::Hand, names::ISLAND, 1),
    ])];

/// The untap symbol ([CR 107.6]): "The untap symbol in an activation cost means 'Untap this
/// permanent.'" Silkbind Faerie, tapped by attacking on P0's turn, is still tapped on P1's, so
/// P0 untaps it there to tap P1's creature before it can attack.
///
/// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
pub const UNTAP: &[Scenario] =
    &[
        Scenario::new("Silkbind Faerie untaps in the opponent's turn to tap their creature")
            .battlefield(P0, &[names::SILKBIND_FAERIE, names::ISLAND, names::ISLAND])
            .battlefield(P1, &[BEARS])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::SILKBIND_FAERIE),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(19),
                ME.tapped(names::SILKBIND_FAERIE, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                ME.activates(names::SILKBIND_FAERIE, 0),
                ME.targets(BEARS),
                // Neither player has anything else to do, so the ability resolves.
                stack(0),
                ME.tapped(names::SILKBIND_FAERIE, 0),
                ME.tapped(names::ISLAND, 2),
                THEM.tapped(BEARS, 1),
            ]),
    ];

/// Milling as a cost ([CR 701.17b]): Millikin's "{T}, Mill a card: Add {C}." mills as it is
/// activated, and is no mana ability ([CR 605.1a]): it waits on the stack, where Stifle counters
/// it, so the card stays milled and no mana is added.
///
/// [CR 701.17b]: https://yawgatog.com/resources/magic-rules/#R70117b
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
pub const MILL: &[Scenario] = &[
    Scenario::new("Millikin mills a card and adds {C} as its ability resolves")
        .battlefield(P0, &[names::MILLIKIN])
        .hand(P0, &[names::ISLAND])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.activates(names::MILLIKIN, 0),
            stack(1),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            ME.mana(ManaColor::Colorless, 0),
            Resolve,
            ME.mana(ManaColor::Colorless, 1),
        ]),
    Scenario::new("Stifle counters Millikin's ability after its card is milled")
        .interaction(&[names::STIFLE])
        .battlefield(P0, &[names::MILLIKIN])
        .hand(P0, &[names::ISLAND])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[names::STIFLE])
        .actions(&[
            ME.activates(names::MILLIKIN, 0),
            THEM.casts(names::STIFLE),
            stack(0),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            ME.mana(ManaColor::Colorless, 0),
            THEM.has(Zone::Graveyard, names::STIFLE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::POWER_ARTIFACT, SCENARIOS),
    (AGATHA, LESS_BY_POWER),
    (names::SPARAS_HEADQUARTERS, CYCLING),
    (names::SILKBIND_FAERIE, UNTAP),
    (names::MILLIKIN, MILL),
];
