//! Extra turns that are skipped as they would begin ([`vellum_card::Rewrite::SkipExtraTurn`]), and a
//! permanent exiled for an extra turn instead of being put into a graveyard
//! ([`vellum_card::Rewrite::ExileAndTakeTurn`]). Each turn's active player is told by who has drawn
//! a card.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

pub const NEXUS: &str = names::UGINS_NEXUS;
const WARP: &str = names::TIME_WARP;
const FORTUNE: &str = names::FINAL_FORTUNE;
const VAULT: &str = names::TIME_VAULT;
const SHATTER: &str = names::SHATTER;
const STORM: &str = names::SHATTERSTORM;
const STEEL: &str = names::SCULPTING_STEEL;
const ATOG: &str = names::ATOG;
const STEAL: &str = names::STEAL_ARTIFACT;
const PEACE: &str = names::REST_IN_PEACE;
const BOOMERANG: &str = names::BOOMERANG;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

const MAIN: TurnStep = TurnStep::PrecombatMain;

/// "If a player would begin an extra turn, that player skips that turn instead" ([CR 614.10]):
/// "Once a step, phase, or turn has started, it can no longer be skipped". The turn waits until it
/// would begin, and only then is it skipped.
///
/// [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410
pub const SKIPPED: &[Scenario] = &[
    Scenario::new("an extra turn is skipped and the turn order goes on")
        .interaction(&[WARP])
        .battlefield(P0, &[NEXUS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WARP])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(WARP),
            ME.targets_player(ME),
            Resolve,
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("the queued turns of both players are skipped")
        .interaction(&[WARP])
        .battlefield(
            P0,
            &[
                NEXUS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[WARP, WARP])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(WARP),
            ME.targets_player(ME),
            Resolve,
            ME.casts(WARP),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("a skipped turn takes its end step's loss with it")
        .interaction(&[FORTUNE])
        .battlefield(P0, &[NEXUS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FORTUNE])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(FORTUNE),
            Resolve,
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
            advance_to(4, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    // The player may still replace the extra turn with the Vault's own skip, which untaps it.
    Scenario::new("a player skips the extra turn to untap Time Vault")
        .interaction(&[VAULT])
        .battlefield(P0, &[NEXUS, VAULT])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(VAULT, 3),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            ME.picks_up_to(VAULT),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
            ME.tapped(VAULT, 0),
        ]),
    Scenario::new("a player who leaves Time Vault tapped skips the extra turn all the same")
        .interaction(&[VAULT])
        .battlefield(P0, &[NEXUS, VAULT])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(VAULT, 3),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            ME.done_picking(),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
            ME.tapped(VAULT, 1),
        ]),
];

/// "If [this] would be put into a graveyard from the battlefield, instead exile it and take an
/// extra turn after this one" ([CR 614.6]): "If an event is replaced, it never happens."
///
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
pub const EXILED: &[Scenario] = &[
    // The turn queued before it left is no longer skipped, and is taken after the newer one.
    Scenario::new("destroying the only Nexus gives its turn and frees the one queued before")
        .interaction(&[WARP, SHATTER])
        .battlefield(
            P0,
            &[
                NEXUS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[WARP, SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(WARP),
            ME.targets_player(ME),
            Resolve,
            ME.casts(SHATTER),
            Resolve,
            ME.has(Zone::Exile, NEXUS, 1),
            ME.has(Zone::Graveyard, NEXUS, 0),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 0),
            advance_to(4, MAIN),
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("the turn of the legend rule's Nexus is skipped by the one that stays")
        .battlefield(P0, &[NEXUS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[NEXUS])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(NEXUS),
            Resolve,
            ME.picks(NEXUS),
            ME.controls(NEXUS, 1),
            ME.has(Zone::Exile, NEXUS, 1),
            ME.has(Zone::Graveyard, NEXUS, 0),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("the legend rule's turn and the last Nexus's are both taken once it is gone")
        .interaction(&[SHATTER])
        .battlefield(
            P0,
            &[
                NEXUS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[NEXUS, SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(NEXUS),
            Resolve,
            ME.picks(NEXUS),
            ME.casts(SHATTER),
            Resolve,
            ME.has(Zone::Exile, NEXUS, 2),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 0),
            advance_to(4, MAIN),
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("a stolen Nexus gives its turn to the player who controlled it")
        .interaction(&[STEAL, SHATTER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[NEXUS])
        .hand(P0, &[STEAL, SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(STEAL),
            Resolve,
            ME.controls(NEXUS, 1),
            ME.casts(SHATTER),
            Resolve,
            THEM.has(Zone::Exile, NEXUS, 1),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("the turn of a copy sacrificed as a cost is skipped by the Nexus it copied")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[STEEL, ATOG])
        .battlefield(P0, &[ATOG, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[NEXUS])
        .hand(P0, &[STEEL])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(STEEL),
            Resolve,
            ME.picks_up_to(NEXUS),
            ME.controls(NEXUS, 1),
            ME.activates(ATOG, 0),
            Resolve,
            ME.has(Zone::Exile, STEEL, 1),
            THEM.controls(NEXUS, 1),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    // In player 1's turn, their extra turn is added first and player 0's last, which is taken first
    // (CR 500.7).
    Scenario::new("two players' Nexuses destroyed at once give turns in turn order")
        .at(2, P1, MAIN)
        .interaction(&[STORM])
        .battlefield(P0, &[NEXUS])
        .battlefield(P1, &[NEXUS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[STORM])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            THEM.casts(STORM),
            Resolve,
            ME.has(Zone::Exile, NEXUS, 1),
            THEM.has(Zone::Exile, NEXUS, 1),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
            advance_to(4, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
            advance_to(5, MAIN),
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    // Rest in Peace would exile it too. Its controller chooses which applies (CR 616.1).
    Scenario::new("a Nexus exiled by its own ability beside Rest in Peace gives a turn")
        .interaction(&[PEACE, SHATTER])
        .battlefield(P0, &[NEXUS, PEACE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(SHATTER),
            Resolve,
            ME.picks(NEXUS),
            ME.has(Zone::Exile, NEXUS, 1),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("a Nexus exiled by Rest in Peace gives no turn")
        .interaction(&[PEACE, SHATTER])
        .battlefield(P0, &[NEXUS, PEACE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(SHATTER),
            Resolve,
            ME.picks(PEACE),
            ME.has(Zone::Exile, NEXUS, 1),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    // The legend rule puts one Nexus into the graveyard; its controller still chooses between its
    // own replacement and Rest in Peace (CR 616.1).
    Scenario::new(
        "the legend rule's Nexus exiled by its own ability beside Rest in Peace gives a turn",
    )
    .interaction(&[PEACE, SHATTER])
    .battlefield(
        P0,
        &[
            NEXUS, PEACE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
        ],
    )
    .hand(P0, &[NEXUS, SHATTER])
    .library(P0, &[PLAINS; 3])
    .library(P1, &[PLAINS; 3])
    .actions(&[
        ME.casts(NEXUS),
        Resolve,
        ME.picks(NEXUS),
        ME.picks(NEXUS),
        ME.has(Zone::Exile, NEXUS, 1),
        ME.casts(SHATTER),
        Resolve,
        ME.picks(PEACE),
        ME.has(Zone::Exile, NEXUS, 2),
        advance_to(2, MAIN),
        ME.has_cards(Zone::Hand, 1),
        THEM.has_cards(Zone::Hand, 0),
        advance_to(3, MAIN),
        ME.has_cards(Zone::Hand, 1),
        THEM.has_cards(Zone::Hand, 1),
    ]),
    Scenario::new("the legend rule's Nexus exiled by Rest in Peace gives no turn")
        .interaction(&[PEACE, SHATTER])
        .battlefield(
            P0,
            &[
                NEXUS, PEACE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[NEXUS, SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(NEXUS),
            Resolve,
            ME.picks(NEXUS),
            ME.picks(PEACE),
            ME.has(Zone::Exile, NEXUS, 1),
            ME.casts(SHATTER),
            Resolve,
            ME.picks(PEACE),
            ME.has(Zone::Exile, NEXUS, 2),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("a Nexus returned to its owner's hand gives no turn")
        .interaction(&[BOOMERANG])
        .battlefield(P0, &[NEXUS, ISLAND, ISLAND])
        .hand(P0, &[BOOMERANG])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(BOOMERANG),
            ME.targets(NEXUS),
            Resolve,
            ME.has(Zone::Hand, NEXUS, 1),
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
];
