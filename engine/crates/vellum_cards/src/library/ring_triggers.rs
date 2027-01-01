//! What asks which creature a player chose as the Ring tempted them ([CR 701.54a]), and the kinds
//! of counters an ability triggered on ([`vellum_card::CounterEffect::PutOneOfEachTriggeredCounterKind`]).
//! Also an instruction that reads the Ring-bearer right after the Ring tempted its player in the
//! same effect.
//!
//! [CR 701.54a]: https://yawgatog.com/resources/magic-rules/#R70154a

use vellum_card::CounterKind;
use vellum_engine::state::CounterKind::{Deathtouch, FirstStrike, Lifelink, PlusOne, Reach};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const FARAMIR: &str = names::FARAMIR_FIELD_COMMANDER;
const CALL: &str = names::CALL_OF_THE_RING;
const ARAGORN: &str = names::ARAGORN_COMPANY_LEADER;
const ESCAPE: &str = names::BIRTHDAY_ESCAPE;
const ONE_RING: &str = names::ONE_RING_TO_RULE_THEM_ALL;
const GIANT: &str = names::HILL_GIANT;
const CREATURE: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const SOLDIER: &str = "Human Soldier Token";

/// `ME` chooses `card` as their Ring-bearer.
const fn bears(card: &'static str) -> Action {
    Action::choose(P0, DecisionKind::ChooseObject, card)
}

/// "Whenever the Ring tempts you, if you chose a creature other than Faramir as your
/// Ring-bearer" ([`vellum_card::Condition::ChoseOtherRingBearer`]).
const OTHER_BEARER: &[Scenario] = &[
    Scenario::new("Faramir makes a Soldier as another creature is chosen, and chosen again")
        .interaction(&[ESCAPE])
        .battlefield(P0, &[FARAMIR, CREATURE, ISLAND, ISLAND])
        .hand(P0, &[ESCAPE, ESCAPE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(ESCAPE),
            Resolve,
            bears(CREATURE),
            ME.ring_bearer(Some(CREATURE)),
            stack(1),
            Resolve,
            ME.controls(SOLDIER, 1),
            ME.casts(ESCAPE),
            Resolve,
            bears(CREATURE),
            stack(1),
            Resolve,
            ME.controls(SOLDIER, 2),
        ]),
    Scenario::new("Faramir makes no Soldier as Faramir is chosen")
        .interaction(&[ESCAPE])
        .battlefield(P0, &[FARAMIR, CREATURE, ISLAND])
        .hand(P0, &[ESCAPE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(ESCAPE),
            Resolve,
            bears(FARAMIR),
            ME.ring_bearer(Some(FARAMIR)),
            stack(0),
            ME.controls(SOLDIER, 0),
        ]),
    // The choice is a fact of the event, so the creature chosen may leave.
    Scenario::new("Faramir makes a Soldier though the chosen creature leaves in response")
        .interaction(&[ESCAPE, names::UNSUMMON])
        .battlefield(P0, &[FARAMIR, CREATURE, ISLAND, ISLAND])
        .hand(P0, &[ESCAPE, names::UNSUMMON])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(ESCAPE),
            Resolve,
            bears(CREATURE),
            stack(1),
            ME.casts(names::UNSUMMON),
            ME.targets(CREATURE),
            Resolve,
            ME.ring_bearer(None),
            Resolve,
            ME.controls(SOLDIER, 1),
        ]),
];

/// "Whenever you choose a creature as your Ring-bearer"
/// ([`vellum_card::TriggerEvent::ChoosesRingBearer`]). Call of the Ring is cast, so that its upkeep
/// ability does not trigger in `XMage`, which begins the turn with the permanents of the setup.
const CHOOSES: &[Scenario] = &[
    Scenario::new("Call of the Ring draws for 2 life each time the same creature is chosen")
        .interaction(&[ESCAPE])
        .battlefield(P0, &[CREATURE, SWAMP, SWAMP, ISLAND, ISLAND])
        .hand(P0, &[CALL, ESCAPE, ESCAPE])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CALL),
            Resolve,
            ME.casts(ESCAPE),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.life(18),
            ME.has(Zone::Hand, ISLAND, 2),
            ME.casts(ESCAPE),
            Resolve,
            stack(1),
            Resolve,
            ME.no(),
            ME.life(18),
            ME.has(Zone::Hand, ISLAND, 3),
        ]),
    // CR 701.54d: the Ring tempts them all the same.
    Scenario::new("Call of the Ring does not trigger with no creature to choose")
        .interaction(&[ESCAPE])
        .battlefield(P0, &[SWAMP, SWAMP, ISLAND])
        .hand(P0, &[CALL, ESCAPE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CALL),
            Resolve,
            ME.casts(ESCAPE),
            Resolve,
            ME.ring_level(1),
            ME.ring_bearer(None),
            stack(0),
            ME.life(20),
        ]),
];

/// "Whenever you put one or more counters on Aragorn, put one of each of those kinds of counters
/// on up to one other target creature."
const THOSE_KINDS: &[Scenario] = &[
    Scenario::new("Aragorn's counter of choice is shared with another creature")
        .interaction(&[ESCAPE])
        .battlefield(P0, &[ARAGORN, CREATURE, ISLAND])
        .hand(P0, &[ESCAPE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(ESCAPE),
            Resolve,
            bears(CREATURE),
            Resolve,
            ME.chooses_counter(CounterKind::FirstStrike),
            ME.target_count(1),
            Resolve,
            ME.counters(ARAGORN, FirstStrike, 1),
            ME.counters(CREATURE, FirstStrike, 1),
            ME.counters(CREATURE, Lifelink, 0),
        ]),
    // Two +1/+1 counters are one kind, so the other creature is given one. The kinds are what the
    // event put, whatever has become of Aragorn since.
    Scenario::new("Aragorn shares one of two counters, though Aragorn leaves in response")
        .interaction(&[names::ELVEN_RITE, names::UNSUMMON])
        .battlefield(
            P0,
            &[ARAGORN, CREATURE, names::FOREST, names::FOREST, ISLAND],
        )
        .hand(P0, &[names::ELVEN_RITE, names::UNSUMMON])
        .actions(&[
            ME.casts(names::ELVEN_RITE),
            ME.target_count(1),
            ME.targets(ARAGORN),
            Resolve,
            ME.target_count(1),
            ME.casts(names::UNSUMMON),
            ME.targets(ARAGORN),
            Resolve,
            ME.controls(ARAGORN, 0),
            Resolve,
            ME.counters(CREATURE, PlusOne, 1),
        ]),
    Scenario::new("Aragorn shares nothing as an opponent puts a counter on Aragorn")
        .interaction(&[names::BATTLEGROWTH])
        .battlefield(P0, &[ARAGORN, CREATURE])
        .battlefield(P1, &[names::FOREST])
        .hand(P1, &[names::BATTLEGROWTH])
        .actions(&[
            THEM.casts(names::BATTLEGROWTH),
            THEM.targets(ARAGORN),
            stack(0),
            ME.counters(ARAGORN, PlusOne, 1),
            ME.counters(CREATURE, PlusOne, 0),
        ]),
];

/// Two kinds put at once are one event, which gives the other creature one of each.
const TWO_KINDS: &[Scenario] = &[
    Scenario::new("Aragorn triggers once for two kinds of counters proliferated")
        .interaction(&[names::BATTLEGROWTH, names::STEADY_PROGRESS])
        .permanents(
            P0,
            &[Permanent::new(ARAGORN)
                .counters(PlusOne, 2)
                .counters(Lifelink, 1)],
        )
        .battlefield(P0, &[CREATURE, names::FOREST, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[names::BATTLEGROWTH, names::STEADY_PROGRESS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::BATTLEGROWTH),
            ME.targets(ARAGORN),
            Resolve,
            ME.target_count(0),
            Resolve,
            ME.casts(names::STEADY_PROGRESS),
            Resolve,
            ME.picks_up_to(ARAGORN),
            ME.target_count(1),
            stack(1),
            Resolve,
            ME.counters(ARAGORN, PlusOne, 2),
            ME.counters(ARAGORN, Lifelink, 2),
            ME.counters(CREATURE, PlusOne, 1),
            ME.counters(CREATURE, Lifelink, 1),
        ]),
    Scenario::new("Aragorn triggers once for the kinds of counters one instruction puts")
        .interaction(&[names::GIFT_OF_THE_VIPER])
        .battlefield(P0, &[ARAGORN, CREATURE, names::FOREST])
        .hand(P0, &[names::GIFT_OF_THE_VIPER])
        .actions(&[
            ME.casts(names::GIFT_OF_THE_VIPER),
            ME.targets(ARAGORN),
            Resolve,
            ME.target_count(1),
            stack(1),
            Resolve,
            ME.counters(CREATURE, PlusOne, 1),
            ME.counters(CREATURE, Reach, 1),
            ME.counters(CREATURE, Deathtouch, 1),
        ]),
];

/// "The Ring tempts you, then each player mills cards equal to your Ring-bearer's power": the
/// mill reads the Ring-bearer that the same effect has just chosen.
const READS_NEW_BEARER: &[Scenario] = &[
    Scenario::new("each player mills the power of the Ring-bearer the same chapter chose")
        .interaction(&[GIANT])
        .battlefield(
            P0,
            &[GIANT, names::GRIZZLY_BEARS, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .hand(P0, &[ONE_RING])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(ONE_RING),
            Resolve,
            stack(1),
            Resolve,
            bears(GIANT),
            ME.ring_bearer(Some(GIANT)),
            ME.has(Zone::Graveyard, ISLAND, 3),
            THEM.has(Zone::Graveyard, ISLAND, 3),
        ]),
    Scenario::new("no player mills as the Ring tempts a player with no creature")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[GIANT])
        .interaction(&[GIANT])
        .hand(P0, &[ONE_RING])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(ONE_RING),
            Resolve,
            stack(1),
            Resolve,
            ME.ring_level(1),
            ME.ring_bearer(None),
            ME.has(Zone::Graveyard, ISLAND, 0),
            THEM.has(Zone::Graveyard, ISLAND, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FARAMIR, OTHER_BEARER),
    (CALL, CHOOSES),
    (ARAGORN, THOSE_KINDS),
    (ARAGORN, TWO_KINDS),
    (ONE_RING, READS_NEW_BEARER),
];
