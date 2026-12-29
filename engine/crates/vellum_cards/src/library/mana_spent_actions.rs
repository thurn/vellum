//! Mana that follows what it is spent on ([CR 106.6]): "or create a delayed triggered ability (see
//! rule 603.7a) that triggers when that mana is spent." Sunken Palace's mana copies a spell or an
//! activated ability, and Forger's Foundry's offers to exile an instant or sorcery spell as it
//! resolves, linked to the Foundry that made the mana (see CR 607.2a).
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_engine::card::ManaColor;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const PALACE: &str = names::SUNKEN_PALACE;
const FOUNDRY: &str = names::FORGERS_FOUNDRY;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const LIONS: &str = names::SAVANNAH_LIONS;
const APE: &str = names::KIRD_APE;
/// "Target player draws three cards." {U}.
const RECALL: &str = names::ANCESTRAL_RECALL;
/// "{U}, Sacrifice this artifact: Return target creature to its owner's hand."
const SPELLBOMB: &str = names::AETHER_SPELLBOMB;
/// "Counter target activated or triggered ability." {U}.
const STIFLE: &str = names::STIFLE;
const COUNTERSPELL: &str = names::COUNTERSPELL;
/// "Target player draws X cards." {X}{2}{U}.
const STROKE: &str = names::STROKE_OF_GENIUS;
/// "Return target permanent to its owner's hand." {U}{U}.
const BOOMERANG: &str = names::BOOMERANG;

/// Sunken Palace, the Islands that pay for its second mana ability, and the seven cards it exiles.
const COPYING: Scenario = Scenario::setup()
    .battlefield(P0, &[PALACE, ISLAND, ISLAND])
    .graveyard(P0, &[FOREST; 7])
    .library(P0, &[ISLAND; 9])
    .library(P1, &[ISLAND; 9]);

const COPIES_WHAT_IT_PAYS_FOR: &[Scenario] = &[
    COPYING
        .titled("Sunken Palace's mana copies the spell it is spent on")
        .interaction(&[RECALL])
        .hand(P0, &[RECALL])
        .actions(&[
            ME.activates(PALACE, 2),
            stack(0),
            ME.mana(ManaColor::Blue, 1),
            ME.has(Zone::Exile, FOREST, 7),
            ME.casts(RECALL),
            ME.targets_player(ME),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.has_cards(Zone::Hand, 3),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    COPYING
        .titled("Sunken Palace's mana copies the activated ability it is spent on")
        .interaction(&[SPELLBOMB, LIONS, APE])
        .battlefield(P0, &[PALACE, ISLAND, ISLAND, SPELLBOMB])
        .battlefield(P1, &[LIONS, APE])
        .actions(&[
            ME.activates(PALACE, 2),
            ME.activates(SPELLBOMB, 0),
            ME.targets(LIONS),
            stack(2),
            Resolve,
            ME.targets(APE),
            stack(2),
            Resolve,
            THEM.controls(APE, 0),
            THEM.controls(LIONS, 1),
            Resolve,
            THEM.controls(LIONS, 0),
        ]),
    // See CR 113.7a: the trigger exists apart from the ability it copies.
    COPYING
        .titled("Sunken Palace copies an ability that was countered in response")
        .interaction(&[SPELLBOMB, LIONS, APE, STIFLE])
        .battlefield(P0, &[PALACE, ISLAND, ISLAND, SPELLBOMB])
        .battlefield(P1, &[LIONS, APE, ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.activates(PALACE, 2),
            ME.activates(SPELLBOMB, 0),
            ME.targets(LIONS),
            THEM.casts(STIFLE),
            THEM.targets(SPELLBOMB),
            Resolve,
            stack(1),
            Resolve,
            ME.targets(APE),
            THEM.controls(APE, 0),
            THEM.controls(LIONS, 1),
        ]),
    COPYING
        .titled("Sunken Palace copies a spell that was countered in response")
        .interaction(&[RECALL])
        .hand(P0, &[RECALL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.activates(PALACE, 2),
            ME.casts(RECALL),
            ME.targets_player(ME),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, RECALL, 1),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    // See CR 707.10f: the copy of a permanent spell becomes a token.
    COPYING
        .titled("Sunken Palace's mana copies an artifact spell, which becomes a token")
        .interaction(&[SPELLBOMB])
        .hand(P0, &[SPELLBOMB])
        .actions(&[
            ME.activates(PALACE, 2),
            ME.casts(SPELLBOMB),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(SPELLBOMB, 1),
            Resolve,
            ME.controls(SPELLBOMB, 2),
        ]),
    COPYING
        .titled("Sunken Palace's first mana ability copies nothing")
        .interaction(&[RECALL])
        .hand(P0, &[RECALL])
        .actions(&[
            ME.activates(PALACE, 1),
            ME.casts(RECALL),
            ME.targets_player(ME),
            ME.has_cards(Zone::Hand, 3),
            ME.has(Zone::Graveyard, FOREST, 7),
        ]),
    // Each mana makes a trigger of its own (see CR 106.6a).
    COPYING
        .titled("Two mana of Sunken Palace spent on one spell copy it twice")
        .interaction(&[BOOMERANG, LIONS, APE, SPELLBOMB])
        .battlefield(P0, &[PALACE, PALACE, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[LIONS, APE, SPELLBOMB])
        .graveyard(P0, &[FOREST; 14])
        .hand(P0, &[BOOMERANG])
        .actions(&[
            ME.activates(PALACE, 2),
            ME.activates(PALACE, 2),
            // With two Islands, and not with the mana that copies.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            ME.mana(ManaColor::Blue, 2),
            ME.casts(BOOMERANG),
            ME.targets(LIONS),
            stack(3),
            Resolve,
            ME.targets(APE),
            Resolve,
            THEM.controls(APE, 0),
            Resolve,
            ME.targets(SPELLBOMB),
            Resolve,
            THEM.controls(SPELLBOMB, 0),
            Resolve,
            THEM.controls(LIONS, 0),
        ]),
];

/// Forger's Foundry, and the Islands that pay for its last ability.
const EXILING: Scenario = Scenario::setup()
    .battlefield(P0, &[FOUNDRY])
    .library(P0, &[ISLAND; 20])
    .library(P1, &[ISLAND; 20]);

const OFFERS_EXILE: &[Scenario] = &[
    EXILING
        .titled("Forger's Foundry exiles a spell as it resolves and casts it again for free")
        .interaction(&[RECALL])
        .permanents(P0, &[Permanent::new(ISLAND).tapped(); 5])
        .hand(P0, &[RECALL])
        .actions(&[
            ME.casts(RECALL),
            ME.targets_player(ME),
            stack(2),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has_cards(Zone::Hand, 3),
            ME.has(Zone::Exile, RECALL, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(FOUNDRY, 2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RECALL),
            ME.targets_player(ME),
            stack(1),
            Resolve,
            // Two draws of three cards and the turn's own.
            ME.has_cards(Zone::Hand, 7),
            ME.has(Zone::Graveyard, RECALL, 1),
        ]),
    EXILING
        .titled("The controller of Forger's Foundry may leave the spell to go to the graveyard")
        .interaction(&[RECALL])
        .hand(P0, &[RECALL])
        .actions(&[
            ME.casts(RECALL),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, RECALL, 1),
        ]),
    EXILING
        .titled("Forger's Foundry doesn't exile a spell that is countered")
        .interaction(&[RECALL])
        .hand(P0, &[RECALL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(RECALL),
            ME.targets_player(ME),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, RECALL, 1),
            ME.has(Zone::Exile, RECALL, 0),
        ]),
    EXILING
        .titled("Forger's Foundry reads X as it was announced")
        .interaction(&[STROKE])
        .battlefield(P0, &[FOUNDRY, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[STROKE])
        .actions(&[
            ME.casts(STROKE),
            ME.x(1),
            ME.targets_player(ME),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, STROKE, 1),
        ]),
    EXILING
        .titled("Forger's Foundry offers to exile a spell of mana value 3")
        .interaction(&[STROKE])
        .battlefield(P0, &[FOUNDRY, ISLAND, ISLAND])
        .hand(P0, &[STROKE])
        .actions(&[
            ME.casts(STROKE),
            ME.targets_player(ME),
            stack(2),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, STROKE, 1),
        ]),
    EXILING
        .titled("Forger's Foundry's mana pays for an artifact spell and does nothing to it")
        .interaction(&[SPELLBOMB])
        .hand(P0, &[SPELLBOMB])
        .actions(&[
            ME.casts(SPELLBOMB),
            stack(1),
            Resolve,
            ME.controls(SPELLBOMB, 1),
        ]),
    // The card is exiled with the Foundry that made the mana (see CR 607.2a), and one that has
    // returned is another object (see CR 400.7).
    EXILING
        .titled("A Forger's Foundry that left and returned doesn't cast the card it exiled")
        .interaction(&[RECALL, BOOMERANG])
        .permanents(P0, &[Permanent::new(ISLAND).tapped(); 8])
        .hand(P0, &[RECALL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.casts(RECALL),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, RECALL, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BOOMERANG),
            THEM.targets(FOUNDRY),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(FOUNDRY),
            Resolve,
            ME.activates(FOUNDRY, 2),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, RECALL, 1),
        ]),
    // The trigger doesn't need the Foundry, as a ruling says, and neither does the exile.
    EXILING
        .titled("A Forger's Foundry that has left still lets its controller exile the spell")
        .interaction(&[BOOMERANG, RECALL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[RECALL])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.casts(RECALL),
            ME.targets_player(ME),
            THEM.casts(BOOMERANG),
            THEM.targets(FOUNDRY),
            ME.controls(FOUNDRY, 0),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, RECALL, 1),
        ]),
    EXILING
        .titled("Two mana of two Foundries on one spell ask which one exiles it")
        .interaction(&[BOOMERANG, LIONS])
        .battlefield(P0, &[FOUNDRY, FOUNDRY])
        .battlefield(P1, &[LIONS])
        .hand(P0, &[BOOMERANG])
        .actions(&[
            ME.casts(BOOMERANG),
            ME.targets(LIONS),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 3),
            ME.picks_up_to(FOUNDRY),
            ME.has(Zone::Exile, BOOMERANG, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(PALACE, COPIES_WHAT_IT_PAYS_FOR), (FOUNDRY, OFFERS_EXILE)];
