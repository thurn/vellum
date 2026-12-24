//! Permanents that enter together, seen by one "whenever one or more ... enter" ability: an effect
//! that acts on each of them, and an "if" about all of them.

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const KAMBAL: &str = names::KAMBAL_PROFITEERING_MAYOR;
const SATORU: &str = names::SATORU_THE_INFILTRATOR;
const ALARM: &str = names::RAISE_THE_ALARM;
const QUINA: &str = names::QUINA_QU_GOURMET;
const MONUMENT: &str = names::ABZAN_MONUMENT;
const BOLT: &str = names::LIGHTNING_BOLT;
const LILIANA: &str = names::LILIANA_DEATH_WIELDER;
const SOLDIER: &str = "Soldier Token";
const FROG: &str = "Frog Token";
const SPIRIT: &str = "Spirit Token";
const ELK: &str = props::VANILLA.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// The other player's turn, in which they can cast Raise the Alarm twice while P0 has Kambal.
const ALARMS: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[KAMBAL])
    .battlefield(P1, &[names::PLAINS; 4])
    .hand(P1, &[ALARM, ALARM]);

/// "For each of them, create a tapped token that's a copy of it", of all the tokens that one event
/// put onto the battlefield. The copies enter together too, so Kambal's other ability triggers
/// once for them ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
/// A token that left before the ability resolves is copied as it last existed ([CR 608.2h]): "the
/// effect uses the object's last known information."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const COPIES_OF_EACH: &[Scenario] = &[
    ALARMS
        .titled("Kambal copies each of two tokens that entered together, tapped")
        .interaction(&[ALARM])
        .actions(&[
            THEM.casts(ALARM),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.tapped(SOLDIER, 2),
            THEM.tapped(SOLDIER, 0),
            stack(1),
            Resolve,
            ME.life(21),
            THEM.life(19),
        ]),
    ALARMS
        .titled("Kambal copies no more tokens the second time in a turn")
        .interaction(&[ALARM])
        .actions(&[
            THEM.casts(ALARM),
            Resolve,
            Resolve,
            Resolve,
            THEM.casts(ALARM),
            Resolve,
            stack(0),
            ME.controls(SOLDIER, 2),
            THEM.controls(SOLDIER, 4),
        ]),
    ALARMS
        .titled("Kambal copies tokens of two kinds that entered together")
        .interaction(&[ALARM, QUINA])
        .battlefield(P1, &[QUINA, names::PLAINS, names::PLAINS])
        .actions(&[
            THEM.casts(ALARM),
            Resolve,
            THEM.controls(FROG, 1),
            stack(1),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.controls(FROG, 1),
            ME.tapped(FROG, 1),
        ]),
    ALARMS
        .titled("Kambal copies a token that died before its ability resolves")
        .interaction(&[ALARM, BOLT])
        .battlefield(P0, &[KAMBAL, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            THEM.casts(ALARM),
            Resolve,
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets(SOLDIER),
            Resolve,
            THEM.controls(SOLDIER, 1),
            Resolve,
            ME.controls(SOLDIER, 2),
        ]),
    Scenario::new("Kambal copies the size of an X/X token that died before its ability resolves")
        .interaction(&[MONUMENT, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KAMBAL, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(
            P1,
            &[
                MONUMENT,
                THOPTER,
                names::PLAINS,
                names::PLAINS,
                names::SWAMP,
                names::FOREST,
            ],
        )
        .actions(&[
            THEM.activates(MONUMENT, 1),
            Resolve,
            THEM.token_pt(SPIRIT, 2, 2),
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets(SPIRIT),
            Resolve,
            THEM.controls(SPIRIT, 0),
            Resolve,
            ME.token_pt(SPIRIT, 2, 2),
        ]),
];

/// P0 has Satoru, cards to draw and a Liliana that can return their creature cards.
const RETURNING: Scenario = Scenario::setup()
    .library(P0, &[names::ISLAND; 4])
    .permanents(
        P0,
        &[Permanent::new(LILIANA).counters(CounterKind::Loyalty, 10)],
    );

/// "If none of them were cast or no mana was spent to cast them": no mana was spent on any of the
/// creatures that entered. What was spent never changes, so a creature that left before the
/// ability resolves is still answered for ([CR 603.4]): "it checks the stated condition again as
/// it resolves."
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
const NO_MANA_SPENT: &[Scenario] = &[
    RETURNING
        .titled("Two creatures returned from a graveyard draw Satoru's controller one card")
        .interaction(&[LILIANA])
        .battlefield(P0, &[SATORU])
        .graveyard(P0, &[ELK, ELK])
        .actions(&[
            ME.activates(LILIANA, 2),
            Resolve,
            ME.controls(ELK, 2),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    RETURNING
        .titled("Satoru returned from a graveyard with another creature draws one card")
        .interaction(&[LILIANA])
        .graveyard(P0, &[SATORU, ELK])
        .actions(&[
            ME.activates(LILIANA, 2),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("A creature cast by paying mana draws no card for Satoru's controller")
        .battlefield(P0, &[SATORU, names::ISLAND, names::ISLAND])
        .library(P0, &[names::ISLAND; 4])
        .hand(P0, &[ELK])
        .actions(&[ME.casts(ELK), Resolve, ME.controls(ELK, 1), stack(0)]),
    Scenario::new("A creature cast for no mana that has died still draws a card for Satoru")
        .interaction(&[BOLT])
        .battlefield(P0, &[SATORU])
        .library(P0, &[names::ISLAND; 4])
        .hand(P0, &[THOPTER])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(THOPTER),
            // Nobody can act any more, so the Bolt and then the ability resolve.
            ME.controls(THOPTER, 0),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Creature tokens draw no card for Satoru's controller")
        .interaction(&[ALARM])
        .battlefield(P0, &[SATORU, names::PLAINS, names::PLAINS])
        .library(P0, &[names::ISLAND; 4])
        .hand(P0, &[ALARM])
        .actions(&[ME.casts(ALARM), Resolve, ME.controls(SOLDIER, 2), stack(0)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(KAMBAL, COPIES_OF_EACH), (SATORU, NO_MANA_SPENT)];
