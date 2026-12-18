//! Alternative permanent costs and delayed or attachment-ending effects: unearth
//! ([CR 702.84](https://yawgatog.com/resources/magic-rules/#R70284)), eternalize
//! ([CR 702.129](https://yawgatog.com/resources/magic-rules/#R702129)), echo
//! ([CR 702.30](https://yawgatog.com/resources/magic-rules/#R70230)), blitz
//! ([CR 702.152](https://yawgatog.com/resources/magic-rules/#R702152)), and bestow
//! ([CR 702.103](https://yawgatog.com/resources/magic-rules/#R702103)).

use vellum_card::{Castings, Colors, FaceIx, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const MUTT: &str = names::SCRAPWORK_MUTT;
const WITNESS: &str = names::TIMELESS_WITNESS;
const GUIDE: &str = names::KARMIC_GUIDE;
const UNDERDOG: &str = names::TENACIOUS_UNDERDOG;
const NANTUKO: &str = names::SPRINGHEART_NANTUKO;
const BEAR: &str = props::VANILLA.card;
const ZOMBIE: &str = names::DREGSCAPE_ZOMBIE;
/// Oust: "Put target creature into its owner's library second from the top."
const OUST: &str = props::SORCERY.card;

/// P0 casts Tenacious Underdog for its blitz cost.
const BLITZED: Action = Action::Cast {
    player: P0,
    card: UNDERDOG,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// P0 casts Springheart Nantuko for its bestow cost.
const BESTOWED: Action = Action::Cast {
    player: P0,
    card: NANTUKO,
    face: FaceIx::BESTOWED,
    costs: Castings::only(0),
};

/// Unearth ([CR 702.84a](https://yawgatog.com/resources/magic-rules/#R70284a)):
/// Scrapwork Mutt returns from the graveyard with haste, attacks, and is exiled at the
/// beginning of the next end step.
pub const UNEARTH_SCENARIOS: &[Scenario] = &[
    Scenario::new("Unearth returns Scrapwork Mutt with haste and exiles it at end of turn")
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .graveyard(P0, &[MUTT])
        .hand(P0, &[props::VANILLA.card])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(MUTT, 1),
            Resolve,
            ME.controls(MUTT, 1),
            Resolve,
            ME.no(),
            ME.attacks_with(MUTT),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, MUTT, 1),
            ME.has(Zone::Graveyard, MUTT, 0),
            ME.controls(MUTT, 0),
        ]),
    Scenario::new("Scrapwork Mutt, unearthed and then put into its library, is exiled instead")
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::PLAINS])
        .graveyard(P0, &[MUTT])
        .hand(P0, &[OUST])
        .actions(&[
            ME.activates(MUTT, 1),
            Resolve,
            Resolve,
            ME.no(),
            ME.casts(OUST),
            Resolve,
            ME.has(Zone::Exile, MUTT, 1),
            ME.has(Zone::Library, MUTT, 0),
        ]),
];

/// Unearth's replacement ([CR 702.84a]): "If it would leave the battlefield, exile it instead
/// of putting it anywhere else." Dregscape Zombie, unearthed and then put into its owner's
/// library by Oust, is exiled instead, and so is not merely kept from dying.
///
/// [CR 702.84a]: https://yawgatog.com/resources/magic-rules/#R70284a
pub const UNEARTHED_LEAVES: &[Scenario] = &[Scenario::new(
    "Dregscape Zombie, unearthed and then put into its library, is exiled instead",
)
.battlefield(P0, &[names::SWAMP, names::PLAINS])
.graveyard(P0, &[ZOMBIE])
.hand(P0, &[OUST])
.actions(&[
    ME.activates(ZOMBIE, 0),
    Resolve,
    ME.casts(OUST),
    Resolve,
    ME.has(Zone::Exile, ZOMBIE, 1),
    ME.has(Zone::Library, ZOMBIE, 0),
])];

/// Eternalize ([CR 702.129a](https://yawgatog.com/resources/magic-rules/#R702129a)):
/// Timeless Witness is exiled from the graveyard as a cost to create a 4/4 black Zombie token
/// copy that triggers its enters ability.
pub const ETERNALIZE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Eternalize exiles Timeless Witness to create a black 4/4 token copy")
            .battlefield(P0, &[names::FOREST; 7])
            .graveyard(P0, &[WITNESS, props::INSTANT.card])
            .library(P0, &[names::FOREST])
            .library(P1, &[names::FOREST])
            .actions(&[
                ME.activates(WITNESS, 1),
                ME.has(Zone::Exile, WITNESS, 1),
                ME.has(Zone::Graveyard, WITNESS, 0),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, props::INSTANT.card, 1),
                ME.controls(WITNESS, 1),
                ME.token_pt(WITNESS, 4, 4),
                ME.colored(Zone::Battlefield, WITNESS, Colors::BLACK),
            ]),
    ];

/// Echo ([CR 702.30a](https://yawgatog.com/resources/magic-rules/#R70230a)):
/// Karmic Guide stays on the battlefield when its echo cost is paid (and does not ask again on
/// later upkeeps), and is sacrificed on the next upkeep if echo is declined.
pub const ECHO_SCENARIOS: &[Scenario] = &[
    Scenario::new("Karmic Guide is sacrificed on the next upkeep when echo is declined")
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[GUIDE])
        .library(P0, &[names::PLAINS; 5])
        .library(P1, &[names::PLAINS; 5])
        .actions(&[
            ME.casts(GUIDE),
            Resolve,
            ME.controls(GUIDE, 1),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, GUIDE, 1),
            ME.controls(GUIDE, 0),
        ]),
    Scenario::new("Karmic Guide stays when echo is paid and does not trigger again")
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[GUIDE])
        .library(P0, &[names::PLAINS; 5])
        .library(P1, &[names::PLAINS; 5])
        .actions(&[
            ME.casts(GUIDE),
            Resolve,
            ME.controls(GUIDE, 1),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.controls(GUIDE, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Upkeep),
            ME.deciding(DecisionKind::Priority, 1),
            ME.controls(GUIDE, 1),
        ]),
];

/// Blitz ([CR 702.152a](https://yawgatog.com/resources/magic-rules/#R702152a)):
/// Tenacious Underdog cast for its blitz cost has haste, attacks, and is sacrificed at the
/// beginning of the next end step, drawing a card.
pub const BLITZ_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Blitz gives Tenacious Underdog haste and sacrifices it at end of turn to draw a card",
)
.battlefield(P0, &[names::SWAMP; 4])
.hand(P0, &[UNDERDOG])
.library(P0, &[names::ISLAND; 3])
.library(P1, &[names::ISLAND; 3])
.actions(&[
    BLITZED,
    Resolve,
    ME.life(18),
    ME.controls(UNDERDOG, 1),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(UNDERDOG),
    advance_to(1, TurnStep::End),
    ME.passes(),
    ME.has(Zone::Graveyard, UNDERDOG, 1),
    ME.controls(UNDERDOG, 0),
    ME.has_cards(Zone::Hand, 1),
])];

/// Bestow ([CR 702.103f](https://yawgatog.com/resources/magic-rules/#R702103f)):
/// Springheart Nantuko cast for its bestow cost enchants a creature with +1/+1, and becomes a
/// 1/1 creature on the battlefield when that creature leaves.
pub const BESTOW_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Bestowed Springheart Nantuko buffs the enchanted creature and becomes a creature when it dies",
)
.battlefield(P0, &[names::FOREST, names::FOREST, BEAR])
.hand(P0, &[NANTUKO])
.battlefield(P1, &[names::ISLAND; 3])
.hand(P1, &[props::REMOVAL.card])
.library(P0, &[names::FOREST])
.library(P1, &[names::ISLAND])
.actions(&[
    BESTOWED,
    Resolve,
    ME.creature(NANTUKO, false),
    ME.pt(BEAR, 3, 2),
    ME.passes(),
    THEM.casts(props::REMOVAL.card),
    THEM.targets(BEAR),
    ME.creature(NANTUKO, true),
    ME.pt(NANTUKO, 1, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SCRAPWORK_MUTT, UNEARTH_SCENARIOS),
    (names::DREGSCAPE_ZOMBIE, UNEARTHED_LEAVES),
    (names::TIMELESS_WITNESS, ETERNALIZE_SCENARIOS),
    (names::KARMIC_GUIDE, ECHO_SCENARIOS),
    (names::TENACIOUS_UNDERDOG, BLITZ_SCENARIOS),
    (names::SPRINGHEART_NANTUKO, BESTOW_SCENARIOS),
];
