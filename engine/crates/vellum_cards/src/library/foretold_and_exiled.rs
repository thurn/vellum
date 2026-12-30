//! Foretell beside what watches cards leave a hand for exile, and permanents that return from exile
//! at the next end step.
//!
//! "Whenever one or more cards are put into exile from your hand or a spell or ability you control
//! exiles one or more permanents from the battlefield"
//! ([`vellum_card::Trigger::exiled_from_hand_or_by_you`]) triggers once for all that is exiled at one
//! time ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." "The first
//! card you foretell each turn" ([`vellum_card::CostedAbilities::FirstForetellEachTurn`]) is about the
//! special action alone ([CR 702.143c]): "If an effect refers to foretelling a card, it means
//! performing the special action associated with a foretell ability."
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 702.143c]: https://yawgatog.com/resources/magic-rules/#R702143c

use vellum_card::CounterKind::{Charge, PlusOne};
use vellum_card::Subtype;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HERO: &str = names::HERO_OF_BRETAGARD;
const RANAR: &str = names::RANAR_THE_EVER_WATCHFUL;
const COSMIC: &str = names::COSMIC_INTERVENTION;
const VALKYRIE: &str = names::ETHEREAL_VALKYRIE;
const SPIRIT: &str = "Spirit Token";
/// {3}{U} 3/3 with flying and foretell {1}{U}.
const RAVEN: &str = names::AUGURY_RAVEN;
/// "Choose one — Exile all artifacts, creatures, enchantments or planeswalkers." {4}{W}{B}
const EVICTION: &str = names::MERCILESS_EVICTION;
/// "Exile target creature. Its controller gains life equal to its power." {W}
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
/// "Destroy target creature." {1}{B}{B}
const MURDER: &str = names::MURDER;
/// "Deals 4 damage to target creature. If that creature would die this turn, exile it instead."
const COIL: &str = names::LAVA_COIL;
/// "If a card or token would be put into a graveyard from anywhere, exile it instead."
const PEACE: &str = names::REST_IN_PEACE;
const ARTIFACT: &str = props::ARTIFACT.card;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

const COUNTS_EXILED: &[Scenario] = &[
    Scenario::new("Hero of Bretagard gets a counter for each player's permanent one spell exiles")
        .interaction(&[EVICTION])
        .battlefield(
            P0,
            &[
                HERO, ARTIFACT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, SWAMP,
            ],
        )
        .battlefield(P1, &[ARTIFACT, ARTIFACT])
        .hand(P0, &[EVICTION])
        .actions(&[
            ME.casts(EVICTION),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(HERO, PlusOne, 3),
            ME.pt(HERO, 4, 4),
        ]),
    Scenario::new("Hero of Bretagard gets a counter for a card its controller foretells")
        .interaction(&[RAVEN])
        .battlefield(P0, &[HERO, ISLAND, ISLAND])
        .hand(P0, &[RAVEN])
        .actions(&[
            ME.activates(RAVEN, 0),
            stack(1),
            Resolve,
            ME.counters(HERO, PlusOne, 1),
        ]),
    Scenario::new("Hero of Bretagard gets nothing when an opponent's spell exiles a permanent")
        .interaction(&[SWORDS])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[HERO, VANILLA])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            THEM.casts(SWORDS),
            THEM.targets(VANILLA),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, VANILLA, 1),
            ME.counters(HERO, PlusOne, 0),
        ]),
    Scenario::new("Hero of Bretagard counts a creature its controller's Lava Coil exiles")
        .interaction(&[COIL])
        .battlefield(P0, &[HERO, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[COIL])
        .actions(&[
            ME.casts(COIL),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            stack(1),
            Resolve,
            ME.counters(HERO, PlusOne, 1),
        ]),
    Scenario::new("Hero of Bretagard is an Angel with five counters and not with four")
        .interaction(&[RAVEN])
        .permanents(P0, &[Permanent::new(HERO).counters(PlusOne, 4)])
        .battlefield(P0, &[VANILLA, ISLAND, ISLAND])
        .hand(P0, &[RAVEN])
        .actions(&[
            ME.has_subtype(HERO, Subtype::Angel, false),
            ME.activates(RAVEN, 0),
            Resolve,
            ME.pt(HERO, 6, 6),
            ME.has_subtype(HERO, Subtype::Angel, true),
            ME.has_subtype(HERO, Subtype::Human, true),
            ME.has_subtype(HERO, Subtype::God, false),
            ME.has_subtype(VANILLA, Subtype::Angel, false),
        ]),
    Scenario::new("Hero of Bretagard is an Angel and a God with ten counters")
        .interaction(&[RAVEN])
        .permanents(P0, &[Permanent::new(HERO).counters(PlusOne, 9)])
        .battlefield(P0, &[VANILLA, ISLAND, ISLAND])
        .hand(P0, &[RAVEN])
        .actions(&[
            ME.has_subtype(HERO, Subtype::Angel, true),
            ME.has_subtype(HERO, Subtype::God, false),
            ME.activates(RAVEN, 0),
            Resolve,
            ME.pt(HERO, 11, 11),
            ME.has_subtype(HERO, Subtype::Angel, true),
            ME.has_subtype(HERO, Subtype::God, true),
            ME.has_subtype(VANILLA, Subtype::God, false),
        ]),
    Scenario::new("Hero of Bretagard counts counters of every kind")
        .permanents(P0, &[Permanent::new(HERO).counters(Charge, 10)])
        .actions(&[
            ME.pt(HERO, 1, 1),
            ME.has_subtype(HERO, Subtype::Angel, true),
            ME.has_subtype(HERO, Subtype::God, true),
        ]),
];

const FIRST_FORETELL: &[Scenario] = &[
    Scenario::new("Ranar has the first card foretold in a turn cost nothing and the second {2}")
        .interaction(&[RAVEN])
        .battlefield(P0, &[RANAR, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[RAVEN, RAVEN])
        .actions(&[
            ME.activates(RAVEN, 0),
            ME.tapped(ISLAND, 0),
            stack(1),
            Resolve,
            ME.controls(SPIRIT, 1),
            ME.activates(RAVEN, 0),
            ME.tapped(ISLAND, 2),
            Resolve,
            ME.controls(SPIRIT, 2),
        ]),
    Scenario::new("A card foretold before Ranar arrived is the first of the turn")
        .interaction(&[RAVEN])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[RANAR, RAVEN, RAVEN])
        .actions(&[
            ME.activates(RAVEN, 0),
            ME.casts(RANAR),
            Resolve,
            ME.controls(RANAR, 1),
            ME.activates(RAVEN, 0),
            ME.tapped(PLAINS, 4),
            ME.tapped(ISLAND, 4),
        ]),
    Scenario::new("Ranar makes one Spirit however many permanents one spell exiles")
        .interaction(&[EVICTION])
        .battlefield(
            P0,
            &[
                RANAR, ARTIFACT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, SWAMP,
            ],
        )
        .battlefield(P1, &[ARTIFACT, ARTIFACT])
        .hand(P0, &[EVICTION])
        .actions(&[
            ME.casts(EVICTION),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(SPIRIT, 1),
        ]),
];

const RETURNS_LATER: &[Scenario] = &[
    Scenario::new("Cosmic Intervention returns a creature that would die at the next end step")
        .interaction(&[MURDER])
        .battlefield(
            P0,
            &[VANILLA, PLAINS, PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP],
        )
        .hand(P0, &[COSMIC, MURDER])
        .actions(&[
            ME.casts(COSMIC),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.has(Zone::Exile, VANILLA, 1),
            ME.has(Zone::Graveyard, VANILLA, 0),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(VANILLA, 1),
            ME.has(Zone::Exile, VANILLA, 0),
        ]),
    Scenario::new("A creature Cosmic Intervention exiles during an end step waits for the next")
        .interaction(&[MURDER])
        .at(1, P0, TurnStep::End)
        .battlefield(
            P0,
            &[VANILLA, PLAINS, PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP],
        )
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .hand(P0, &[COSMIC, MURDER])
        .actions(&[
            ME.casts(COSMIC),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.has(Zone::Exile, VANILLA, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.has(Zone::Exile, VANILLA, 1),
            advance_to(2, TurnStep::End),
            Resolve,
            ME.controls(VANILLA, 1),
        ]),
    Scenario::new("A token Cosmic Intervention exiles does not return")
        .interaction(&[RANAR, MURDER])
        .battlefield(
            P0,
            &[RANAR, PLAINS, PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP],
        )
        .permanents(P0, &[Permanent::token(SPIRIT)])
        .hand(P0, &[COSMIC, MURDER])
        .actions(&[
            ME.casts(COSMIC),
            Resolve,
            ME.casts(MURDER),
            ME.targets(SPIRIT),
            Resolve,
            // Cosmic Intervention's effect is the one that exiles the Spirit, so Ranar makes
            // another.
            stack(1),
            Resolve,
            ME.controls(SPIRIT, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("The controller of a dying creature chooses between two effects that exile it")
        .interaction(&[MURDER, PEACE])
        .battlefield(
            P0,
            &[
                VANILLA, PEACE, PLAINS, PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[COSMIC, MURDER])
        .actions(&[
            ME.casts(COSMIC),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(PEACE),
            ME.has(Zone::Exile, VANILLA, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(VANILLA, 0),
        ]),
];

const BECOMES_FORETOLD: &[Scenario] =
    &[
        Scenario::new("A card Ethereal Valkyrie exiles is cast on a later turn for {2} less")
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6])
            .hand(P0, &[VALKYRIE, props::SHIELDED.card])
            .actions(&[
                ME.casts(VALKYRIE),
                Resolve,
                Resolve,
                ME.picks(props::SHIELDED.card),
                ME.has(Zone::Exile, props::SHIELDED.card, 1),
                advance_to(3, TurnStep::PrecombatMain),
                vellum_scenario::Action::Cast {
                    player: P0,
                    card: props::SHIELDED.card,
                    face: vellum_card::FaceIx::FRONT,
                    costs: vellum_card::Castings::NONE.with_keyed(3),
                },
                // {3}{W} less {2}, paid with one land of each kind.
                ME.tapped(PLAINS, 1),
                ME.tapped(ISLAND, 1),
                Resolve,
                ME.controls(props::SHIELDED.card, 1),
            ]),
    ];

/// Every scenario here, each under the card it is about, so that the card's check runs it as it does
/// the card's own ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (HERO, COUNTS_EXILED),
    (RANAR, FIRST_FORETELL),
    (COSMIC, RETURNS_LATER),
    (VALKYRIE, BECOMES_FORETOLD),
];
