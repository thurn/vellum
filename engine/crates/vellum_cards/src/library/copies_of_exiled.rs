//! Permanents that become copies of creature cards in exile, chosen as the ability resolves: one
//! exiled with the permanent ([CR 607.2a]), or one of those whose exile made the ability trigger
//! ([CR 400.7e]).
//!
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
//! [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const LAZAV: &str = names::LAZAV_WEARER_OF_FACES;
const KAYA: &str = names::KAYA_SPIRITS_JUSTICE;

const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const JUDGMENT: &str = names::FINAL_JUDGMENT;
/// "Investigate", for a token that is no creature.
const PRESS: &str = names::PRESS_FOR_ANSWERS;
const EPHEMERATE: &str = names::EPHEMERATE;
const BOG: &str = names::BOJUKA_BOG;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const GEIST: &str = props::FLIER.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const CLUE: &str = "Clue Token";
const SPIRIT: &str = "Spirit Token";

/// Sacrifices a Clue to pay for its own ability, above which what triggers on that is put.
const CRACK: Action = ME.activates(CLUE, 0);

/// "Whenever you sacrifice a Clue, you may have Lazav become a copy of a creature card exiled
/// with it until end of turn."
const EXILED_WITH_IT: &[Scenario] = &[
    Scenario::new("A card exiled as it attacked is copied when a Clue is sacrificed")
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND])
        .graveyard(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LAZAV),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.controls(CLUE, 1),
            CRACK,
            Resolve,
            ME.yes(),
            ME.controls(LAZAV, 0),
            ME.pt(BEARS, 2, 2),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(BEARS, 0),
            ME.pt(LAZAV, 2, 3),
        ]),
    Scenario::new("Its controller may keep it as it is when a Clue is sacrificed")
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND])
        .graveyard(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LAZAV),
            Resolve,
            CRACK,
            Resolve,
            ME.no(),
            ME.controls(LAZAV, 1),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Only a creature card exiled with it can be copied")
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND])
        .graveyard(P1, &[PLAINS])
        .exile(P0, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LAZAV),
            Resolve,
            THEM.has(Zone::Exile, PLAINS, 1),
            CRACK,
            Resolve,
            ME.controls(LAZAV, 1),
            stack(1),
        ]),
];

/// The Spirit token the scenarios begin with: "Create a 1/1 white and black Spirit creature token
/// with flying."
const SPIRIT_FIRST: Action = ME.activates(KAYA, 2);

/// "Whenever one or more creatures you control and/or creature cards in your graveyard are put
/// into exile, you may choose a creature card from among them. Until end of turn, target token you
/// control becomes a copy of it, except it has flying."
const EXILED_TOGETHER: &[Scenario] = &[
    Scenario::new("A token becomes a copy of the creature card just exiled")
        .interaction(&[SWORDS])
        .battlefield(P0, &[KAYA, BEARS, PLAINS])
        // With a land left to play, the turn goes no further by itself.
        .hand(P0, &[SWORDS, ISLAND])
        .actions(&[
            SPIRIT_FIRST,
            Resolve,
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(SPIRIT, 0),
            ME.token_pt(BEARS, 2, 2),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(BEARS, 0),
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("The copy of an exiled creature card has flying")
        .interaction(&[SWORDS])
        .battlefield(P0, &[KAYA, BEARS, PLAINS])
        .battlefield(P1, &[SAMBAR])
        // A token that may attack at once, which XMage and Forge can't begin with.
        .permanents(P0, &[Permanent::token(SPIRIT)])
        .hand(P0, &[SWORDS])
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            // Their creature without flying is not asked to block.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Any one creature card of those exiled together is chosen")
        .interaction(&[BOG, SWORDS])
        .battlefield(P0, &[KAYA, PLAINS])
        // With something left to cast, the turn goes no further by itself.
        .hand(P0, &[BOG, SWORDS])
        .graveyard(P0, &[BEARS, ISLAND, SAMBAR])
        .actions(&[
            SPIRIT_FIRST,
            Resolve,
            ME.plays(BOG),
            ME.targets_player(ME),
            Resolve,
            stack(1),
            Resolve,
            // The two creature cards, without the land.
            ME.yes(),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(SAMBAR),
            ME.token_pt(SAMBAR, 2, 1),
        ]),
    Scenario::new("A creature an opponent controls is not among those exiled")
        .battlefield(
            P0,
            &[
                KAYA, BEARS, GEIST, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[JUDGMENT, PRESS])
        .interaction(&[JUDGMENT, PRESS])
        .actions(&[
            ME.casts(PRESS),
            ME.targets(BEARS),
            Resolve,
            ME.casts(JUDGMENT),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(GEIST),
            ME.controls(CLUE, 0),
            ME.token_pt(GEIST, 3, 1),
        ]),
    Scenario::new("A creature token put into exile is a creature but no card to choose")
        .interaction(&[SWORDS, PRESS])
        .battlefield(P0, &[KAYA, PLAINS, ISLAND, ISLAND])
        .hand(P0, &[SWORDS, PRESS])
        .actions(&[
            SPIRIT_FIRST,
            Resolve,
            ME.casts(PRESS),
            Resolve,
            ME.casts(SWORDS),
            Resolve,
            ME.controls(SPIRIT, 0),
            stack(1),
            Resolve,
            stack(0),
            ME.controls(CLUE, 1),
        ]),
    Scenario::new("A creature card that has left exile can't be chosen")
        .interaction(&[EPHEMERATE])
        .battlefield(P0, &[KAYA, BEARS, PLAINS])
        .hand(P0, &[EPHEMERATE])
        .actions(&[
            SPIRIT_FIRST,
            Resolve,
            ME.casts(EPHEMERATE),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(SPIRIT, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A creature exiled from an opponent's control triggers nothing")
        .interaction(&[SWORDS])
        .battlefield(P0, &[KAYA, PLAINS])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SWORDS])
        .actions(&[
            SPIRIT_FIRST,
            Resolve,
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            stack(0),
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("A creature of each player is exiled, and the player's own card is copied")
        .permanents(
            P0,
            &[
                Permanent::new(KAYA).counters(CounterKind::Loyalty, 3),
                Permanent::new(BEARS),
            ],
        )
        .interaction(&[PRESS])
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[PRESS, ISLAND])
        .battlefield(P1, &[SAMBAR, GEIST])
        .actions(&[
            ME.casts(PRESS),
            ME.targets(BEARS),
            Resolve,
            ME.activates(KAYA, 3),
            ME.target_count(1),
            ME.targets(SAMBAR),
            Resolve,
            THEM.controls(GEIST, 1),
            THEM.has(Zone::Exile, SAMBAR, 1),
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(CLUE, 0),
            ME.token_pt(BEARS, 2, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(LAZAV, EXILED_WITH_IT), (KAYA, EXILED_TOGETHER)];
