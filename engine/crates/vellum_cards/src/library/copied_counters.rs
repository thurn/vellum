//! "Counter target instant or sorcery spell that targets you. If there are two or more instant
//! and/or sorcery cards in your graveyard, you may copy the spell countered this way."
//! ([CR 707.10]): the copy is offered only of a spell that was countered, and has everything
//! chosen for it.
//!
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const REBUTTAL: &str = names::PSYCHIC_REBUTTAL;
const BOLT: &str = names::LIGHTNING_BOLT;
const SPIKE: &str = names::LAVA_SPIKE;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const INSTANT: &str = props::INSTANT.card;
const SORCERY: &str = props::SORCERY.card;
const BEARS: &str = props::GREEN_CREATURE.card;

/// Player 1's turn. Player 0 holds the counterspell and the mana for it, with `graveyard`.
const fn attacked(name: &'static str, graveyard: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[REBUTTAL])
        .graveyard(P0, graveyard)
}

/// With two cards the copy is offered, and with one it is not: the resolving spell is still on
/// the stack and never counts, and an opponent's countered card is in their graveyard.
const MASTERY: &[Scenario] = &[
    attacked(
        "The countered spell is copied at a new target",
        &[INSTANT, SORCERY],
    )
    .interaction(&[BOLT])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[BOLT])
    .actions(&[
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        ME.casts(REBUTTAL),
        Resolve,
        THEM.has(Zone::Graveyard, BOLT, 1),
        ME.yes(),
        ME.targets_player(THEM),
        stack(1),
        ME.has(Zone::Graveyard, REBUTTAL, 1),
        Resolve,
        THEM.life(17),
        ME.life(20),
    ]),
    attacked(
        "The copy may keep the countered spell's target",
        &[INSTANT, SORCERY],
    )
    .interaction(&[BOLT])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[BOLT])
    .actions(&[
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        ME.casts(REBUTTAL),
        Resolve,
        ME.yes(),
        ME.targets_player(ME),
        Resolve,
        ME.life(17),
        THEM.life(20),
    ]),
    attacked("The copy may be declined", &[INSTANT, SORCERY])
        .interaction(&[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(REBUTTAL),
            Resolve,
            ME.no(),
            stack(0),
            ME.life(20),
            THEM.life(20),
        ]),
    attacked(
        "One instant or sorcery card offers no copy",
        &[INSTANT, BEARS],
    )
    .interaction(&[BOLT])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[BOLT])
    .actions(&[
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        ME.casts(REBUTTAL),
        stack(0),
        THEM.has(Zone::Graveyard, BOLT, 1),
        ME.has(Zone::Graveyard, REBUTTAL, 1),
        ME.life(20),
    ]),
    Scenario::new("The player's own countered spell counts, once it is in their graveyard")
        .interaction(&[BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[REBUTTAL, BOLT])
        .graveyard(P0, &[INSTANT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            ME.casts(REBUTTAL),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.life(20),
        ]),
    attacked(
        "The graveyard is counted as the spell resolves",
        &[INSTANT, SORCERY],
    )
    .interaction(&[BOLT, names::TORMODS_CRYPT])
    .battlefield(P1, &[MOUNTAIN, names::TORMODS_CRYPT])
    .hand(P1, &[BOLT])
    .actions(&[
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        THEM.passes(),
        ME.casts(REBUTTAL),
        THEM.activates(names::TORMODS_CRYPT, 0),
        THEM.targets_player(ME),
        Resolve,
        ME.has(Zone::Exile, INSTANT, 1),
        Resolve,
        stack(0),
        THEM.has(Zone::Graveyard, BOLT, 1),
        ME.life(20),
    ]),
];

/// No copy is offered of a spell that can't be countered, or that was no longer a legal target
/// (see CR 608.2b).
const NOT_COUNTERED: &[Scenario] = &[
    attacked(
        "A spell that can't be countered is not copied",
        &[INSTANT, SORCERY],
    )
    .interaction(&[names::URZAS_RAGE])
    .battlefield(P1, &[MOUNTAIN; 3])
    .hand(P1, &[names::URZAS_RAGE])
    .actions(&[
        THEM.casts(names::URZAS_RAGE),
        THEM.targets_player(ME),
        ME.casts(REBUTTAL),
        Resolve,
        stack(0),
        ME.life(17),
        THEM.life(20),
    ]),
    Scenario::new("A spell countered in response is not copied")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[REBUTTAL, names::COUNTERSPELL])
        .graveyard(P0, &[INSTANT, SORCERY])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(REBUTTAL),
            ME.casts(names::COUNTERSPELL),
            ME.targets(BOLT),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, REBUTTAL, 1),
            ME.life(20),
        ]),
];

/// The copy has the targets, the X, the mode and the costs paid of the countered spell, and those cards
/// spliced onto it. A copy of a spell is countered and copied as the spell is.
const CHOICES_KEPT: &[Scenario] = &[
    attacked(
        "Each target of the copy may be kept or changed",
        &[INSTANT, SORCERY],
    )
    .interaction(&[names::FORKED_BOLT])
    .permanents(P0, &[Permanent::new(BEARS)])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[names::FORKED_BOLT])
    .actions(&[
        THEM.casts(names::FORKED_BOLT),
        THEM.target_count(2),
        THEM.targets_player(ME),
        THEM.targets(BEARS),
        ME.casts(REBUTTAL),
        Resolve,
        ME.yes(),
        ME.targets_player(THEM),
        ME.targets(BEARS),
        Resolve,
        THEM.life(19),
        ME.life(20),
        ME.controls(BEARS, 1),
    ]),
    attacked("The copy has the countered spell's X", &[INSTANT, SORCERY])
        .interaction(&[names::BLAZE])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[names::BLAZE])
        .actions(&[
            THEM.casts(names::BLAZE),
            THEM.x(4),
            THEM.targets_player(ME),
            ME.casts(REBUTTAL),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    attacked(
        "The copy has the countered spell's mode",
        &[INSTANT, SORCERY],
    )
    .interaction(&[names::BOROS_CHARM])
    .battlefield(P1, &[MOUNTAIN, names::PLAINS])
    .hand(P1, &[names::BOROS_CHARM])
    .actions(&[
        THEM.casts(names::BOROS_CHARM),
        THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
        THEM.targets_player(ME),
        ME.casts(REBUTTAL),
        Resolve,
        ME.yes(),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(16),
    ]),
    attacked("The copy of a kicked spell is kicked", &[INSTANT, SORCERY])
        .interaction(&[names::BURST_LIGHTNING])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[names::BURST_LIGHTNING])
        .actions(&[
            Action::Cast {
                player: P1,
                card: names::BURST_LIGHTNING,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            THEM.targets_player(ME),
            ME.casts(REBUTTAL),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    attacked(
        "The copy has the text spliced onto the countered spell",
        &[INSTANT, SORCERY],
    )
    .interaction(&[SPIKE, names::EVERMIND])
    .battlefield(P1, &[MOUNTAIN, ISLAND, ISLAND])
    .hand(P1, &[SPIKE, names::EVERMIND])
    .actions(&[
        THEM.casts(SPIKE),
        THEM.picks_up_to(names::EVERMIND),
        THEM.targets_player(ME),
        ME.casts(REBUTTAL),
        Resolve,
        ME.yes(),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(17),
        ME.life(20),
        ME.has_cards(Zone::Hand, 1),
    ]),
    Scenario::new("A copy of a spell is countered and copied")
        .interaction(&[BOLT, names::FORK])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[REBUTTAL])
        .graveyard(P0, &[INSTANT, SORCERY])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P1, &[BOLT, names::FORK])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(THEM),
            THEM.casts(names::FORK),
            Resolve,
            THEM.targets_player(ME),
            stack(2),
            ME.casts(REBUTTAL),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.life(17),
            Resolve,
            THEM.life(14),
            ME.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REBUTTAL, MASTERY),
    (REBUTTAL, NOT_COUNTERED),
    (REBUTTAL, CHOICES_KEPT),
];
