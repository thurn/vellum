//! Affinity that a permission gives the one spell cast under it ([CR 702.41a]), tokens that each
//! take an Equipment, and a spell exiled from the stack to pay for an ability ([CR 118.1]): "A cost
//! is an action or payment necessary to take another action".
//!
//! [CR 118.1]: https://yawgatog.com/resources/magic-rules/#R1181
//! [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const CHISS_GORIA: &str = names::CHISS_GORIA_FORGE_TYRANT;
const FROGMITE: &str = names::FROGMITE;
const ENFORCER: &str = names::MYR_ENFORCER;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;
const COUNTERSPELL: &str = props::INSTANT.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

const fn can_cast(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card,
        available,
    })
}

const ONE_SPELL_WITH_AFFINITY: &[Scenario] = &[
    // Frogmite's own affinity takes {2} off for two artifacts, and Chiss-Goria's {2} more.
    Scenario::new("A countered spell with two affinities for artifacts uses up the one cast")
        .interaction(&[FROGMITE])
        .battlefield(P0, &[CHISS_GORIA, THOPTER, EQUIPMENT])
        .battlefield(P1, &[ISLAND, ISLAND])
        // The free creature in hand gives its player something to do once the other can't be cast.
        .hand(P0, &[THOPTER])
        .hand(P1, &[COUNTERSPELL])
        .library(P0, &[FROGMITE, THOPTER, BEARS, MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHISS_GORIA),
            ME.done_attacking(),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            can_cast(THOPTER, true),
            can_cast(BEARS, false),
            ME.casts(FROGMITE),
            // Nobody can respond, so Counterspell resolves at once.
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, FROGMITE, 1),
            can_cast(THOPTER, false),
        ]),
    // With two artifacts the exiled Enforcer costs {7} less {2} twice, and with three the Frogmite
    // in hand costs {4} less {3} once.
    Scenario::new("Only the artifact cast from among the exiled cards has affinity twice")
        .interaction(&[ENFORCER, FROGMITE])
        .battlefield(
            P0,
            &[
                CHISS_GORIA,
                THOPTER,
                EQUIPMENT,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[FROGMITE])
        .library(P0, &[ENFORCER, BEARS, BEARS, BEARS, BEARS, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHISS_GORIA),
            ME.done_attacking(),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ENFORCER),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            ME.casts(FROGMITE),
            ME.tapped(MOUNTAIN, 4),
            Resolve,
            ME.controls(ENFORCER, 1),
            ME.controls(FROGMITE, 1),
        ]),
];

const GAMBIT: &str = names::GOLDWARDENS_GAMBIT;
const PROCESSION: &str = names::ANOINTED_PROCESSION;
const REBEL: &str = vellum_card_shared::tokens::REBEL_TOKEN;

const EQUIPMENT_FOR_EACH_TOKEN: &[Scenario] = &[
    // The first token can take the Equipment. Nothing is left to offer the other nine.
    Scenario::new("Ten Rebels are offered one Equipment once")
        .interaction(&[PROCESSION])
        .battlefield(
            P0,
            &[
                PROCESSION, EQUIPMENT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[GAMBIT])
        .actions(&[
            ME.casts(GAMBIT),
            ME.tapped(MOUNTAIN, 7),
            Resolve,
            ME.yes(),
            ME.controls(REBEL, 10),
            ME.token_pt(REBEL, 3, 3),
        ]),
    Scenario::new("With no Equipment the five Rebels are offered nothing")
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[GAMBIT])
        .actions(&[
            ME.casts(GAMBIT),
            Resolve,
            ME.controls(REBEL, 5),
            ME.token_pt(REBEL, 2, 2),
            ME.passes(),
            ME.attacks_with(REBEL),
        ]),
];

const POD: &str = names::SYNTHESIS_POD;
const BLAZE: &str = names::BLAZE;
const BOLT: &str = names::LIGHTNING_BOLT;
const TWINCAST: &str = names::TWINCAST;

const EXILED_SPELLS: &[Scenario] = &[
    // See CR 202.3e: on the stack X is the announced number, so the mana value is 3 and not 1.
    Scenario::new("Synthesis Pod counts the announced X of the spell exiled to pay for it")
        .interaction(&[BLAZE, FROGMITE])
        .battlefield(P0, &[POD, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BLAZE])
        .library(P1, &[ISLAND, BEARS, FROGMITE, ISLAND])
        .actions(&[
            ME.can_activate(POD, false),
            ME.casts(BLAZE),
            ME.x(2),
            ME.targets_player(THEM),
            ME.activates(POD, 0),
            ME.has(Zone::Exile, BLAZE, 1),
            ME.life(18),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, FROGMITE),
            Resolve,
            ME.controls(FROGMITE, 1),
            THEM.has_cards(Zone::Library, 3),
            THEM.life(20),
        ]),
    // The opponent's Counterspell can't pay, so nothing is asked, and it loses its target.
    Scenario::new("Only a spell its controller controls can be exiled for Synthesis Pod")
        .interaction(&[BOLT])
        .battlefield(P0, &[POD, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[BOLT])
        .hand(P1, &[COUNTERSPELL])
        .library(P1, &[ISLAND, BEARS, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            ME.activates(POD, 0),
            ME.has(Zone::Exile, BOLT, 1),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has_cards(Zone::Library, 2),
            Resolve,
            THEM.has(Zone::Graveyard, COUNTERSPELL, 1),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
    Scenario::new("With no card of that mana value Synthesis Pod only shuffles")
        .interaction(&[BOLT, FROGMITE])
        .battlefield(P0, &[POD, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P1, &[ISLAND, FROGMITE, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.activates(POD, 0),
            Resolve,
            THEM.has_cards(Zone::Library, 3),
            THEM.has_cards(Zone::Exile, 0),
            THEM.life(20),
        ]),
    // See CR 707.10: a copy of a spell is itself a spell. The Bolt it copies is the opponent's, so
    // the copy is the only one that can pay, and it has the Bolt's mana value once it is gone.
    Scenario::new("A copy of a spell can be exiled for Synthesis Pod and has its mana value")
        .interaction(&[BOLT, TWINCAST])
        .battlefield(P0, &[POD, MOUNTAIN, ISLAND, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[TWINCAST])
        .hand(P1, &[BOLT])
        .library(P1, &[ISLAND, BEARS, ISLAND])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            ME.activates(POD, 0),
            ME.life(18),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, BOLT, 0),
            THEM.has(Zone::Exile, BOLT, 0),
            THEM.life(20),
        ]),
    Scenario::new("Synthesis Pod does nothing once its target opponent has left the game")
        .interaction(&[BOLT])
        .seats(3)
        .battlefield(P0, &[POD, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P1, &[BEARS])
        .library(P2, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.activates(POD, 0),
            ME.targets_player(THEM),
            ME.has(Zone::Exile, BOLT, 1),
            Action::Concede { player: P1 },
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Exile, BEARS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CHISS_GORIA, ONE_SPELL_WITH_AFFINITY),
    (GAMBIT, EQUIPMENT_FOR_EACH_TOKEN),
    (POD, EXILED_SPELLS),
];
