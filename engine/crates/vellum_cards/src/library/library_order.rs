//! Effects that keep the order and identity of cards across choices made in a library.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ARTHUR: &str = names::ARTHUR_MARIGOLD_KNIGHT;
const BAUBLE: &str = names::URZAS_BAUBLE;
const OATH: &str = names::OATH_OF_DRUIDS;
const PORTENT: &str = names::PORTENT;
const RECRUITER: &str = names::GOBLIN_RECRUITER;
const ROOM: &str = names::POLLUTED_CISTERN_DIM_OUBLIETTE;
const VAULT: &str = names::LIM_DULS_VAULT;
const WINTER: &str = names::WINTER_CYNICAL_OPPORTUNIST;
const BEARS: &str = props::GREEN_CREATURE.card;

const PEACE: &str = names::REST_IN_PEACE;

const ISLANDS: &[Permanent] = &[Permanent::new(names::ISLAND); 6];

/// "As many times as you choose, you may pay 1 life" (see CR 608.2d): none, or once before
/// the last five looked at go back on top.
pub const LOOK_AGAIN: &[Scenario] = &[
    Scenario::new("paying once costs one life before the spell finishes")
        .permanents(
            P0,
            &[Permanent::new(names::ISLAND), Permanent::new(names::SWAMP)],
        )
        .hand(P0, &[VAULT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(VAULT),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.life(19),
            ME.has(Zone::Graveyard, VAULT, 1),
        ]),
    Scenario::new("paying once bottoms a short library and looks at it again")
        .permanents(
            P0,
            &[Permanent::new(names::ISLAND), Permanent::new(names::SWAMP)],
        )
        .hand(P0, &[VAULT])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(VAULT),
            Resolve,
            ME.yes(),
            ME.picks(names::ISLAND),
            ME.no(),
            ME.picks(names::PLAINS),
            ME.life(19),
            ME.library_top(&[names::PLAINS, names::ISLAND]),
        ]),
    Scenario::new("declining to pay keeps the cards in the order chosen")
        .permanents(
            P0,
            &[Permanent::new(names::ISLAND), Permanent::new(names::SWAMP)],
        )
        .hand(P0, &[VAULT])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(VAULT),
            Resolve,
            ME.no(),
            ME.picks(names::ISLAND),
            ME.life(20),
            ME.library_top(&[names::ISLAND, names::PLAINS]),
        ]),
];

/// "Look at the top three cards of target player's library", with fewer than three there.
pub const REORDER_THEIRS: &[Scenario] = &[Scenario::new(
    "a library of two is put back in the order chosen and draws at the next upkeep",
)
.permanents(P0, ISLANDS)
.hand(P0, &[PORTENT])
.library(P0, &[names::PLAINS, names::ISLAND])
.library(P1, &[names::SWAMP, names::MOUNTAIN])
.actions(&[
    ME.casts(PORTENT),
    ME.targets_player(THEM),
    Resolve,
    ME.picks(names::MOUNTAIN),
    ME.no(),
    THEM.library_top(&[names::MOUNTAIN, names::SWAMP]),
    advance_to(2, TurnStep::Upkeep),
    Resolve,
    ME.has(Zone::Hand, names::PLAINS, 1),
])];

/// "Look at a card at random in target player's hand", with a hand and with none.
pub const RANDOM_LOOK: &[Scenario] = &[
    Scenario::new("the only card of a hand is looked at and stays there")
        .battlefield(P0, &[BAUBLE])
        .hand(P1, &[names::SWAMP])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.activates(BAUBLE, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Hand, names::SWAMP, 1),
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("an empty hand shows nothing and the card is still drawn")
        .battlefield(P0, &[BAUBLE])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.activates(BAUBLE, 0),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
];

/// The cards a search found go on top after the shuffle, and a search may find none.
pub const SEARCH_TO_TOP: &[Scenario] = &[
    Scenario::new("the Goblin found is above the shuffled library")
        .permanents(P0, &[Permanent::new(names::MOUNTAIN); 2])
        .hand(P0, &[RECRUITER])
        .library(P0, &[names::ISLAND, RECRUITER, names::PLAINS])
        .actions(&[
            ME.casts(RECRUITER),
            Resolve,
            Resolve,
            ME.picks_up_to(RECRUITER),
            ME.library_top(&[RECRUITER]),
        ]),
    Scenario::new("a library with no Goblin is shuffled and nothing goes on top")
        .permanents(P0, &[Permanent::new(names::MOUNTAIN); 2])
        .hand(P0, &[RECRUITER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(RECRUITER),
            Resolve,
            Resolve,
            ME.library_top(&[names::ISLAND, names::ISLAND]),
        ]),
];

/// "That player chooses target player who ... is their opponent": the player whose upkeep it
/// is compares creatures with their own.
pub const UPKEEP_REVEAL: &[Scenario] =
    &[
        Scenario::new("a player with fewer creatures reveals until a creature and keeps it")
            .battlefield(P0, &[OATH, BEARS])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(
                P1,
                &[
                    names::PLAINS,
                    names::ISLAND,
                    BEARS,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                THEM.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, names::ISLAND, 1),
                THEM.has(Zone::Graveyard, names::PLAINS, 1),
            ]),
    ];

/// "Return that creature to its owner's hand at end of combat": only the one that entered.
pub const ENTER_AND_RETURN: &[Scenario] = &[
    Scenario::new("the creature put in attacking returns at end of combat")
        .battlefield(P0, &[ARTHUR, props::VANILLA.card])
        .library(P0, &[BEARS, names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(ARTHUR),
            ME.attacks_with(props::VANILLA.card),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 1),
            advance_to(1, TurnStep::EndOfCombat),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.controls(props::VANILLA.card, 1),
            THEM.life(12),
        ]),
    Scenario::new("a creature that left and came back before then stays")
        .interaction(&[names::CLOUDSHIFT])
        .battlefield(P0, &[ARTHUR, props::VANILLA.card])
        .permanents(P0, &[Permanent::new(names::PLAINS)])
        .hand(P0, &[names::CLOUDSHIFT])
        .library(P0, &[BEARS, names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.passes(),
            ME.passes(),
            ME.attacks_with(ARTHUR),
            ME.attacks_with(props::VANILLA.card),
            Resolve,
            ME.yes(),
            ME.casts(names::CLOUDSHIFT),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(BEARS, 1),
        ]),
];

/// "With four or more card types among them": four types are exiled and one permanent comes
/// back, and three types are not enough to be asked.
pub const EXILE_TYPES: &[Scenario] = &[
    Scenario::new("four card types are exiled and the creature returns")
        .battlefield(P0, &[WINTER])
        .graveyard(
            P0,
            &[
                BEARS,
                names::ISLAND,
                props::INSTANT.card,
                props::SORCERY.card,
            ],
        )
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(props::SORCERY.card),
            ME.picks(BEARS),
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, names::ISLAND, 1),
        ]),
    Scenario::new("three card types in the graveyard exile nothing")
        .battlefield(P0, &[WINTER])
        .graveyard(P0, &[BEARS, names::ISLAND, props::INSTANT.card])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const ROOM_AND_SWAMPS: &[Permanent] = &[
    Permanent::new(ROOM).doors(true, false),
    Permanent::new(names::SWAMP),
    Permanent::new(names::SWAMP),
    Permanent::new(names::SWAMP),
    Permanent::new(names::SWAMP),
    Permanent::new(names::SWAMP),
];

/// One mill event counts each card type once, and the door's own creature comes back.
pub const MILLED_TYPES: &[Scenario] =
    &[
        Scenario::new("unlocking the second door mills three types and returns the creature")
            .permanents(P0, ROOM_AND_SWAMPS)
            .library(
                P0,
                &[BEARS, names::ISLAND, props::INSTANT.card, names::PLAINS],
            )
            .library(P1, &[names::ISLAND])
            .actions(&[
                ME.unlocks(ROOM, "Dim Oubliette"),
                Resolve,
                ME.controls(BEARS, 1),
                Resolve,
                THEM.life(17),
            ]),
    ];

/// A mill that a replacement effect sends to exile puts nothing into a graveyard.
pub const MILL_REPLACED: &[Scenario] =
    &[
        Scenario::new("cards exiled instead of milled trigger nothing")
            .interaction(&[PEACE])
            .battlefield(P1, &[PEACE])
            .permanents(P0, ROOM_AND_SWAMPS)
            .library(
                P0,
                &[BEARS, names::ISLAND, props::INSTANT.card, names::PLAINS],
            )
            .library(P1, &[names::ISLAND])
            .actions(&[
                ME.unlocks(ROOM, "Dim Oubliette"),
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
                THEM.life(20),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VAULT, LOOK_AGAIN),
    (PORTENT, REORDER_THEIRS),
    (BAUBLE, RANDOM_LOOK),
    (RECRUITER, SEARCH_TO_TOP),
    (OATH, UPKEEP_REVEAL),
    (ARTHUR, ENTER_AND_RETURN),
    (WINTER, EXILE_TYPES),
    (ROOM, MILLED_TYPES),
    (ROOM, MILL_REPLACED),
];
