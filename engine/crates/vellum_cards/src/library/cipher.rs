//! Cipher ([CR 702.99]): encoding a spell card on a creature, staying encoded across controller
//! changes and losing the creature type, unlinking on zone changes, multiple encoded cards,
//! declining the copy, spell copies not encoding, and layer 6 timestamps with ability removal.
//!
//! [CR 702.99]: https://yawgatog.com/resources/magic-rules/#R70299

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const STRINGS: &str = names::HIDDEN_STRINGS;
const FLIER: &str = props::FLIER.card;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const TREASON: &str = names::ACT_OF_TREASON;
const COPTER: &str = names::SMUGGLERS_COPTER;
const WITNESS: &str = names::WITNESS_PROTECTION;
const TWINCAST: &str = names::TWINCAST;

pub static BY_CARD: &[(&str, &[Scenario])] = &[(STRINGS, SCENARIOS)];

const SCENARIOS: &[Scenario] = &[
    // CR 702.99a: declining to cast the copy leaves the card encoded in exile so it triggers again
    // on a later combat.
    Scenario::new("declining the encoded copy leaves the card encoded for later combats")
        .hand(P0, &[STRINGS, ISLAND])
        .battlefield(P0, &[ISLAND, ISLAND, FLIER])
        .battlefield(P1, &[FOREST, SWAMP])
        .actions(&[
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(FLIER),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Exile, STRINGS, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.yes(),
            ME.no(),
            THEM.tapped(FOREST, 1),
            ME.has(Zone::Exile, STRINGS, 1),
        ]),
    // CR 702.99b-c: a token creature is a legal host; when the token leaves the battlefield, the
    // encoded card remains in exile unencoded.
    Scenario::new("a token creature can host an encoded card and unlinks when it leaves")
        .interaction(&[ALARM, SWORDS])
        .hand(P0, &[ALARM, STRINGS, ISLAND])
        .hand(P1, &[SWORDS])
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[PLAINS, FOREST, SWAMP])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(SOLDIER),
            ME.has(Zone::Exile, STRINGS, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(SOLDIER),
            ME.done_attacking(),
            THEM.passes(),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.yes(),
            ME.no(),
            THEM.tapped(FOREST, 1),
            THEM.casts(SWORDS),
            THEM.targets(SOLDIER),
            ME.has(Zone::Exile, STRINGS, 1),
            ME.controls(SOLDIER, 1),
        ]),
    // CR 702.99c: when the host changes controller, the card remains encoded on it and its new
    // controller controls the combat-damage trigger.
    Scenario::new("changing the host's controller gives the new controller the cipher trigger")
        .interaction(&[TREASON])
        .hand(P0, &[STRINGS])
        .hand(P1, &[TREASON, MOUNTAIN])
        .battlefield(P0, &[ISLAND, ISLAND, FLIER, FOREST, SWAMP])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(FLIER),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TREASON),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(FLIER),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(17),
            Resolve,
            THEM.chooses(DecisionKind::CastOffer, STRINGS),
            THEM.targets(FOREST),
            THEM.targets(SWAMP),
            Resolve,
            THEM.yes(),
            THEM.no(),
            ME.tapped(FOREST, 1),
            ME.has(Zone::Exile, STRINGS, 1),
        ]),
    // CR 702.99c: a host that stops being a creature remains encoded and triggers again once it
    // becomes a creature on a later turn.
    Scenario::new("an encoded card stays encoded after the host stops being a creature")
        .interaction(&[COPTER])
        .hand(P0, &[STRINGS, ISLAND])
        .battlefield(P0, &[ISLAND, ISLAND, COPTER, FLIER])
        .battlefield(P1, &[FOREST, SWAMP])
        .actions(&[
            ME.activates(COPTER, 2),
            Resolve,
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(COPTER),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            // Turn ends: Smuggler's Copter stops being a creature, but stays encoded.
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(COPTER, 2),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COPTER),
            Resolve,
            ME.no(),
            advance_to(3, TurnStep::CombatDamage),
            THEM.life(17),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.yes(),
            ME.no(),
            THEM.tapped(FOREST, 1),
        ]),
    // CR 702.99a: multiple cards encoded on one creature each trigger independently.
    Scenario::new("two cards encoded on the same creature both trigger on combat damage")
        .hand(P0, &[STRINGS, STRINGS, ISLAND])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, FLIER])
        .battlefield(P1, &[FOREST, SWAMP])
        .actions(&[
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(FLIER),
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(FLIER),
            ME.has(Zone::Exile, STRINGS, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.yes(),
            ME.no(),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.yes(),
            THEM.tapped(FOREST, 1),
            THEM.tapped(SWAMP, 1),
        ]),
    // CR 113.7a: once the combat-damage trigger is on the stack, removing the host creature does
    // not prevent copying and casting the encoded card.
    Scenario::new("removing the host before the cipher trigger resolves still copies the card")
        .interaction(&[SWORDS])
        .hand(P0, &[STRINGS, ISLAND])
        .hand(P1, &[SWORDS])
        .battlefield(P0, &[ISLAND, ISLAND, FLIER])
        .battlefield(P1, &[PLAINS, FOREST, SWAMP])
        .actions(&[
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(FLIER),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(FLIER),
            THEM.passes(),
            advance_to(1, TurnStep::CombatDamage),
            ME.passes(),
            THEM.casts(SWORDS),
            Resolve,
            ME.controls(FLIER, 0),
            ME.chooses(DecisionKind::CastOffer, STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.yes(),
            ME.no(),
            THEM.tapped(FOREST, 1),
            ME.has(Zone::Exile, STRINGS, 1),
        ]),
    // CR 613.7a: encoding after an ability-removing effect has a later timestamp in layer 6, so
    // the creature has the cipher trigger.
    Scenario::new(
        "encoding on a creature that already lost its abilities still grants the trigger",
    )
    .interaction(&[WITNESS])
    .hand(P0, &[STRINGS, ISLAND])
    .hand(P1, &[WITNESS])
    .battlefield(P0, &[ISLAND, ISLAND, FLIER])
    .battlefield(P1, &[ISLAND, FOREST, SWAMP])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(WITNESS),
        Resolve,
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(STRINGS),
        ME.targets(FOREST),
        ME.targets(SWAMP),
        Resolve,
        ME.no(),
        ME.no(),
        ME.picks_up_to(FLIER),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(FLIER),
        advance_to(3, TurnStep::CombatDamage),
        THEM.life(19),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, STRINGS),
        ME.targets(FOREST),
        ME.targets(SWAMP),
        Resolve,
        ME.yes(),
        ME.no(),
        THEM.tapped(FOREST, 1),
    ]),
    // CR 613.7a: removing a creature's abilities after a card is encoded on it removes the cipher
    // trigger, while the card stays encoded in exile.
    Scenario::new("losing abilities after encoding removes the cipher trigger")
        .interaction(&[WITNESS])
        .hand(P0, &[STRINGS])
        .hand(P1, &[WITNESS])
        .battlefield(P0, &[ISLAND, ISLAND, FLIER])
        .battlefield(P1, &[ISLAND, FOREST, SWAMP])
        .actions(&[
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks_up_to(FLIER),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(WITNESS),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            advance_to(3, TurnStep::CombatDamage),
            THEM.life(19),
            stack(0),
            ME.has(Zone::Exile, STRINGS, 1),
        ]),
    // CR 702.99a: a copy of a spell with cipher is not represented by a card, so it cannot be
    // encoded; only the original card is offered for encoding.
    Scenario::new("a copy of a spell with cipher on the stack cannot be encoded")
        .interaction(&[TWINCAST])
        .hand(P0, &[STRINGS, TWINCAST, ISLAND])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, FLIER])
        .battlefield(P1, &[FOREST, SWAMP])
        .actions(&[
            ME.casts(STRINGS),
            ME.targets(FOREST),
            ME.targets(SWAMP),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets(FOREST),
            ME.targets(SWAMP),
            // Copy of Hidden Strings resolves: asks tap/untap, never asks to encode.
            Resolve,
            ME.yes(),
            ME.no(),
            THEM.tapped(FOREST, 1),
            // Original Hidden Strings resolves: asks tap/untap, then encodes on Flier.
            Resolve,
            ME.no(),
            ME.yes(),
            ME.picks_up_to(FLIER),
            THEM.tapped(SWAMP, 1),
            ME.has(Zone::Exile, STRINGS, 1),
            ME.has(Zone::Graveyard, STRINGS, 0),
        ]),
];
