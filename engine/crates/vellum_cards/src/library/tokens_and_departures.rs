//! Tempting offer token creation ([`vellum_card::ChoiceEffect::TemptWithTokens`]),
//! paired token creation and fighting ([`vellum_card::KeywordEffect::FightPairedTokens`]),
//! and delayed sacrifice departures (stolen tokens, early removal, and attacking LKI).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to};

use crate::{names, props};

const TEMPT: &str = names::TEMPT_WITH_VENGEANCE;
const PREDATION: &str = names::EZURIS_PREDATION;
const CRASHER: &str = names::SANDSTORM_CRASHER;
const ZURGO: &str = names::ZURGO_STORMRENDER;
const PROCESSION: &str = names::ANOINTED_PROCESSION;
const SEIZING: &str = names::WORD_OF_SEIZING;
const MURDER: &str = names::MURDER;
const BEARS: &str = props::GREEN_CREATURE.card;
const WURM: &str = names::MEANDERING_TOWERSHELL;
const ELEMENTAL: &str = "Elemental Token";
const BEAST: &str = "Phyrexian Beast Token";
const WARRIOR: &str = "Warrior Token";
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;

/// Tempting offer token creation ([CR 608.2c], [CR 701.7a]).
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
/// [CR 701.7a]: https://yawgatog.com/resources/magic-rules/#R7017a
pub const TEMPT_WITH_TOKENS: &[Scenario] = &[
    Scenario::new("Tempt with Vengeance creates extra tokens when an opponent accepts")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[TEMPT])
        .actions(&[
            ME.casts(TEMPT),
            ME.x(2),
            Resolve,
            THEM.yes(),
            THEM.controls(ELEMENTAL, 2),
            ME.controls(ELEMENTAL, 4),
        ]),
    Scenario::new("Tempt with Vengeance creates no extra tokens when an opponent declines")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[TEMPT])
        .actions(&[
            ME.casts(TEMPT),
            ME.x(2),
            Resolve,
            THEM.no(),
            THEM.controls(ELEMENTAL, 0),
            ME.controls(ELEMENTAL, 2),
        ]),
    Scenario::new("Tempt with Vengeance with X=0 skips the offer and creates no tokens")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[TEMPT])
        .actions(&[
            ME.casts(TEMPT),
            ME.x(0),
            Resolve,
            THEM.controls(ELEMENTAL, 0),
            ME.controls(ELEMENTAL, 0),
        ]),
];

/// Paired token creation and fighting ([CR 701.14a], [CR 701.14b]).
///
/// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
/// [CR 701.14b]: https://yawgatog.com/resources/magic-rules/#R70114b
pub const FIGHT_PAIRED_TOKENS: &[Scenario] = &[
    Scenario::new(
        "Ezuri's Predation creates a Beast for each opposing creature and fights each pair",
    )
    .interaction(&[WURM])
    .battlefield(P0, &[FOREST; 8])
    .battlefield(P1, &[BEARS, WURM])
    .hand(P0, &[PREDATION])
    .actions(&[
        ME.casts(PREDATION),
        Resolve,
        ME.controls(BEAST, 1),
        THEM.controls(BEARS, 0),
        THEM.has(Zone::Graveyard, BEARS, 1),
        THEM.controls(WURM, 1),
    ]),
    Scenario::new("Ezuri's Predation creates no tokens when opponents control no creatures")
        .battlefield(P0, &[FOREST; 8])
        .hand(P0, &[PREDATION])
        .actions(&[ME.casts(PREDATION), Resolve, ME.controls(BEAST, 0)]),
    Scenario::new("Anointed Procession creates an extra Beast that does not fight")
        .interaction(&[PROCESSION, WURM])
        .battlefield(
            P0,
            &[
                PROCESSION, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .battlefield(P1, &[WURM])
        .hand(P0, &[PREDATION])
        .actions(&[
            ME.casts(PREDATION),
            Resolve,
            ME.controls(BEAST, 1),
            THEM.controls(WURM, 1),
        ]),
];

/// Delayed sacrifice on exert copy ([CR 701.43d], [CR 603.7]).
///
/// [CR 701.43d]: https://yawgatog.com/resources/magic-rules/#R70143d
/// [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
pub const EXERT_COPY_DEPARTURE: &[Scenario] = &[Scenario::new(
    "Sandstorm Crasher exerts to copy a creature and sacrifices the copy at the next end step",
)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(P0, &[CRASHER, BEARS])
.library(P0, &[MOUNTAIN; 3])
.library(P1, &[MOUNTAIN; 3])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(CRASHER),
    ME.done_attacking(),
    ME.yes(),
    ME.targets(BEARS),
    Resolve,
    ME.controls(BEARS, 2),
    advance_to(2, TurnStep::Upkeep),
    ME.controls(BEARS, 1),
])];

/// Delayed sacrifice on mobilize token: stolen token, removal before end step, and LKI attacking
/// trigger ([CR 702.181], [CR 603.7]).
///
/// [CR 702.181]: https://yawgatog.com/resources/magic-rules/#R702181
/// [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
pub const MOBILIZE_DEPARTURES: &[Scenario] = &[
    Scenario::new("Zurgo Stormrender does not sacrifice a stolen mobilize token at the end step")
        .interaction(&[SEIZING])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ZURGO])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[SEIZING])
        .library(P0, &[MOUNTAIN; 3])
        .library(P1, &[MOUNTAIN; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(ZURGO),
            Resolve,
            ME.controls(WARRIOR, 1),
            ME.passes(),
            THEM.casts(SEIZING),
            THEM.targets(WARRIOR),
            THEM.controls(WARRIOR, 1),
            ME.controls(WARRIOR, 0),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(WARRIOR, 1),
        ]),
    Scenario::new(
        "Zurgo Stormrender draws when an attacking token dies before the delayed sacrifice",
    )
    .interaction(&[MURDER])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[ZURGO])
    .battlefield(P1, &[SWAMP; 3])
    .hand(P1, &[MURDER])
    .library(P0, &[MOUNTAIN; 3])
    .library(P1, &[SWAMP; 3])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(ZURGO),
        Resolve,
        ME.controls(WARRIOR, 1),
        ME.passes(),
        THEM.casts(MURDER),
        THEM.targets(WARRIOR),
        // Murder and Zurgo's leaves-the-battlefield trigger resolve, drawing a card because
        // the token was attacking.
        ME.controls(WARRIOR, 0),
        ME.has_cards(Zone::Hand, 1),
        advance_to(2, TurnStep::Upkeep),
        // Zurgo deals 3 combat damage (20 -> 17); no extra 1 life lost because the token was
        // attacking when it died.
        THEM.life(17),
        ME.controls(WARRIOR, 0),
    ]),
];

/// This module's scenarios by the card that has the effect ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TEMPT, TEMPT_WITH_TOKENS),
    (PREDATION, FIGHT_PAIRED_TOKENS),
    (CRASHER, EXERT_COPY_DEPARTURE),
    (ZURGO, MOBILIZE_DEPARTURES),
];
