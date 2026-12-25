//! Suspected and harnessed permanents (see [CR 701.60a], [CR 701.64a]), and the clauses that
//! came with them: a draw up to a number, the first or second draw of a turn, a cost that taps
//! two permanents as an ability resolves, and a card returned together with its target.
//!
//! [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
//! [CR 701.64a]: https://yawgatog.com/resources/magic-rules/#R70164a

use vellum_card::CounterKind;
use vellum_engine::Zone;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const JAMESON: &str = names::J_JONAH_JAMESON;
const STONE: &str = names::THE_SOUL_STONE;
const DOCTOR: &str = names::DOCTOR_OCTOPUS_MASTER_PLANNER;
const LADY: &str = names::LADY_OCTOPUS_INSPIRED_INVENTOR;
const RENT: &str = names::RENT_IS_DUE;
const SANDMAN: &str = names::SANDMAN_SHIFTING_SCOUNDREL;
const SASH: &str = names::LION_SASH;
const CORONER: &str = names::AGENCY_CORONER;
const LAMMASU: &str = names::ABSOLVING_LAMMASU;
const ALIBI: &str = names::AIRTIGHT_ALIBI;
const CONCENTRATE: &str = names::CONCENTRATE;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const TREASURE: &str = "Treasure Token";
const SCIMITAR: &str = props::EQUIPMENT.card;

/// "Suspect up to one target creature": the creature has menace, which one blocker can't
/// stop, and it can't block.
const SUSPECT: &[Scenario] = &[
    Scenario::new("A creature J. Jonah Jameson suspects has menace")
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, BEARS],
        )
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[JAMESON])
        .actions(&[
            ME.casts(JAMESON),
            Resolve,
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("A creature J. Jonah Jameson suspects can't block")
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, BEARS],
        )
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[JAMESON])
        .actions(&[
            ME.casts(JAMESON),
            Resolve,
            ME.target_count(1),
            ME.targets(SAMBAR),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(0),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            ME.controls(TREASURE, 0),
        ]),
];

/// "If the sacrificed creature was suspected", asked of a creature that has left the battlefield.
const WAS_SUSPECTED: &[Scenario] = &[
    Scenario::new("Agency Coroner draws two cards for a creature J. Jonah Jameson suspected")
        .interaction(&[JAMESON])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .permanents(
            P0,
            &[
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(CORONER),
                Permanent::new(BEARS),
            ],
        )
        .hand(P0, &[JAMESON])
        .library(P0, &[names::SWAMP; 4])
        .actions(&[
            ME.casts(JAMESON),
            Resolve,
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            ME.activates(CORONER, 0),
            ME.picks(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Agency Coroner draws one card for a creature beside a suspected one")
        .interaction(&[JAMESON])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .permanents(
            P0,
            &[
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(CORONER),
                Permanent::new(BEARS),
            ],
        )
        .hand(P0, &[JAMESON])
        .library(P0, &[names::SWAMP; 4])
        .actions(&[
            ME.casts(JAMESON),
            Resolve,
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            ME.activates(CORONER, 0),
            ME.picks(JAMESON),
            Resolve,
            ME.has(Zone::Graveyard, JAMESON, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "All suspected creatures are no longer suspected": the creature can block again.
const NO_LONGER_SUSPECTED: &[Scenario] =
    &[
        Scenario::new("A creature Absolving Lammasu clears can block again")
            .interaction(&[JAMESON])
            .battlefield(P0, &[names::MOUNTAIN; 3])
            .permanents(
                P0,
                &[
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(BEARS),
                ],
            )
            .battlefield(P1, &[SAMBAR])
            .hand(P0, &[JAMESON, LAMMASU])
            .actions(&[
                ME.casts(JAMESON),
                Resolve,
                ME.target_count(1),
                ME.targets(SAMBAR),
                Resolve,
                ME.casts(LAMMASU),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                THEM.chooses(DecisionKind::Blocker, SAMBAR),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
    ];

/// "Enchanted creature ... can't become suspected", and the Aura's trigger that ends the status.
const CANT_BE_SUSPECTED: &[Scenario] = &[
    Scenario::new("J. Jonah Jameson can't suspect a creature with Airtight Alibi")
        .interaction(&[JAMESON])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .permanents(
            P0,
            &[
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
                Permanent::new(BEARS),
            ],
        )
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[JAMESON, ALIBI])
        .actions(&[
            ME.casts(ALIBI),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.pt(BEARS, 4, 4),
            ME.casts(JAMESON),
            Resolve,
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(0),
            THEM.chooses(DecisionKind::Blocker, SAMBAR),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            ME.controls(TREASURE, 0),
        ]),
    Scenario::new("Airtight Alibi ends the suspicion of the creature it enchants")
        .interaction(&[JAMESON])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .permanents(
            P0,
            &[
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
                Permanent::new(BEARS),
            ],
        )
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[JAMESON, ALIBI])
        .actions(&[
            ME.casts(JAMESON),
            Resolve,
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            ME.casts(ALIBI),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(0),
            THEM.chooses(DecisionKind::Blocker, SAMBAR),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
        ]),
];

/// "∞ —": the ability is there only once the permanent is harnessed.
const HARNESS: &[Scenario] = &[
    Scenario::new("The Soul Stone returns a creature in the upkeep after it is harnessed")
        .battlefield(P0, &[names::SWAMP; 7])
        .permanents(P0, &[Permanent::new(STONE), Permanent::new(BEARS)])
        .graveyard(P0, &[FLIER])
        .library(P0, &[names::SWAMP; 3])
        .library(P1, &[names::SWAMP; 3])
        .actions(&[
            ME.activates(STONE, 1),
            ME.has(Zone::Exile, BEARS, 1),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.controls(FLIER, 1),
        ]),
    Scenario::new("The Soul Stone is harnessed by exiling the creature that paid for it")
        .interaction(&[names::LLANOWAR_ELVES])
        .battlefield(P0, &[names::SWAMP; 6])
        .permanents(
            P0,
            &[Permanent::new(STONE), Permanent::new(names::LLANOWAR_ELVES)],
        )
        .actions(&[
            ME.activates(STONE, 1),
            ME.has(Zone::Exile, names::LLANOWAR_ELVES, 1),
            Resolve,
        ]),
    Scenario::new("The Soul Stone does nothing in an upkeep before it is harnessed")
        .battlefield(P0, &[STONE])
        .graveyard(P0, &[FLIER])
        .library(P0, &[names::SWAMP; 3])
        .library(P1, &[names::SWAMP; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Graveyard, FLIER, 1),
        ]),
];

/// "Draw cards equal to the difference", below the hand size the condition asks for and at it.
const DIFFERENCE: &[Scenario] = &[
    Scenario::new("Doctor Octopus, Master Planner draws up to eight cards")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOCTOR])
        .hand(P0, &[names::ISLAND; 3])
        .library(P0, &[names::SWAMP; 7])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 8),
        ]),
    Scenario::new("Doctor Octopus, Master Planner draws nothing with eight cards in hand")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOCTOR])
        .hand(P0, &[names::ISLAND; 8])
        .library(P0, &[names::SWAMP; 3])
        .library(P1, &[names::SWAMP; 3])
        .actions(&[advance_to(2, TurnStep::Upkeep), ME.has_cards(Zone::Hand, 8)]),
];

/// "Whenever you draw your first or second card each turn": the third card of the turn does
/// not trigger.
const FIRST_OR_SECOND_DRAW: &[Scenario] =
    &[
        Scenario::new("Lady Octopus, Inspired Inventor gets counters for two of three cards drawn")
            .interaction(&[CONCENTRATE])
            .battlefield(
                P0,
                &[
                    LADY,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .hand(P0, &[CONCENTRATE, SCIMITAR])
            .library(P0, &[names::ISLAND; 4])
            .actions(&[
                ME.casts(CONCENTRATE),
                Resolve,
                stack(2),
                Resolve,
                Resolve,
                ME.counters(LADY, CounterKind::Ingenuity, 2),
                ME.activates(LADY, 1),
                Resolve,
                ME.chooses(vellum_engine::DecisionKind::CastOffer, SCIMITAR),
                Resolve,
                ME.controls(SCIMITAR, 1),
            ]),
    ];

/// "You may tap two untapped creatures and/or Treasures you control. If you do, ...
/// Otherwise, ...": a creature that has just entered may be tapped, since the cost is not its
/// own {T} ability (see CR 302.6), and with fewer than two nothing is asked (see CR 118.3).
const TAP_TWO: &[Scenario] = &[
    Scenario::new("Rent Is Due taps a new creature and a Treasure and draws a card")
        // J. Jonah Jameson is here for its Treasure token.
        .interaction(&[JAMESON])
        .battlefield(P1, &[JAMESON])
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(RENT),
                Permanent::new(BEARS).sick(),
                Permanent::token(TREASURE),
                Permanent::new(SAMBAR),
            ],
        )
        .library(P0, &[names::PLAINS; 2])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(TREASURE),
            ME.tapped(BEARS, 1),
            ME.tapped(TREASURE, 1),
            ME.tapped(SAMBAR, 0),
            ME.has_cards(Zone::Hand, 1),
            ME.controls(RENT, 1),
        ]),
    Scenario::new("Rent Is Due taps two of three creatures and draws a card")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[RENT, BEARS, SAMBAR, FLIER])
        .library(P0, &[names::PLAINS; 2])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(FLIER),
            ME.tapped(BEARS, 1),
            ME.tapped(FLIER, 1),
            ME.tapped(SAMBAR, 0),
            ME.has_cards(Zone::Hand, 1),
            ME.controls(RENT, 1),
        ]),
    Scenario::new("Rent Is Due is sacrificed when its controller declines to tap")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[RENT, BEARS, SAMBAR])
        .library(P0, &[names::PLAINS; 2])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.done_picking(),
            ME.tapped(BEARS, 0),
            ME.has_cards(Zone::Hand, 0),
            ME.has(Zone::Graveyard, RENT, 1),
        ]),
    Scenario::new("Rent Is Due is sacrificed with one creature to tap")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[RENT, BEARS])
        .library(P0, &[names::PLAINS; 2])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.tapped(BEARS, 0),
            ME.has_cards(Zone::Hand, 0),
            ME.has(Zone::Graveyard, RENT, 1),
        ]),
];

/// "Return this card and target land card from your graveyard to the battlefield tapped":
/// both at once, and neither once the land is no longer there (see CR 608.2b).
const TOGETHER: &[Scenario] = &[
    Scenario::new("Sandman, Shifting Scoundrel returns with a land card")
        .battlefield(P0, &[names::FOREST; 5])
        .graveyard(P0, &[SANDMAN, names::MOUNTAIN])
        .actions(&[
            ME.activates(SANDMAN, 2),
            Resolve,
            ME.tapped(SANDMAN, 1),
            ME.tapped(names::MOUNTAIN, 1),
            ME.pt(SANDMAN, 6, 6),
        ]),
    Scenario::new("Sandman, Shifting Scoundrel stays in the graveyard without its target")
        .interaction(&[SASH])
        .battlefield(P0, &[names::FOREST; 5])
        .permanents(P0, &[Permanent::new(names::PLAINS), Permanent::new(SASH)])
        .graveyard(P0, &[SANDMAN, names::MOUNTAIN])
        .actions(&[
            ME.activates(SANDMAN, 2),
            ME.activates(SASH, 0),
            ME.targets(names::MOUNTAIN),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, SANDMAN, 1),
            ME.has(Zone::Exile, names::MOUNTAIN, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JAMESON, SUSPECT),
    (CORONER, WAS_SUSPECTED),
    (LAMMASU, NO_LONGER_SUSPECTED),
    (ALIBI, CANT_BE_SUSPECTED),
    (STONE, HARNESS),
    (DOCTOR, DIFFERENCE),
    (LADY, FIRST_OR_SECOND_DRAW),
    (RENT, TAP_TWO),
    (SANDMAN, TOGETHER),
];
