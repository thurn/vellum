//! Costs to attack that are not mana ([CR 508.1h]), "can't be blocked unless all creatures
//! defending player controls block it" ([CR 509.1b]) and tokens created blocking ([CR 509.4]).
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const SERPENT: &str = names::FLOODTIDE_SERPENT;
const BRIMAZ: &str = names::BRIMAZ_KING_OF_ORESKOS;
const KRAKEN: &str = names::TROMOKRATIS;
const CAT: &str = "Cat Soldier Token";

/// A 2/1.
const GROUND: &str = props::VANILLA.card;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// "Creatures you control get +1/+1."
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
/// "Creatures can't attack you unless their controller pays {2} for each creature they control
/// that's attacking you."
const PROPAGANDA: &str = names::PROPAGANDA;
/// A 3/4 enchantment creature: "Whenever an opponent draws a card, this creature deals 1 damage to
/// that player."
const UNRAVELER: &str = names::FATE_UNRAVELER;
/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until
/// end of turn."
const TREASON: &str = names::ACT_OF_TREASON;
/// "Return target creature to its owner's hand."
const UNSUMMON: &str = names::UNSUMMON;
/// "Whenever this creature becomes blocked by a creature, that creature's controller loses 2 life
/// and you gain 2 life."
const SOWER: &str = names::GLOOM_SOWER;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

const RETURNS: DecisionKind = DecisionKind::ChooseObject;
const BLOCK: DecisionKind = DecisionKind::Blocker;
const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const TO_MAIN: Action = advance_to(1, TurnStep::PostcombatMain);

/// "This creature can't attack unless you return an enchantment you control to its owner's hand."
/// The enchantment is back in the hand before damage is dealt, so the Anthem adds none.
const RETURN_TO_ATTACK: &[Scenario] = &[
    Scenario::new("Floodtide Serpent attacks for the return of an enchantment")
        .interaction(&[ANTHEM])
        .battlefield(P0, &[SERPENT, ANTHEM])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SERPENT),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.has(Zone::Hand, ANTHEM, 1),
            ME.attacking(SERPENT, 1),
            TO_MAIN,
            THEM.life(16),
        ]),
    Scenario::new("with no enchantment Floodtide Serpent can't attack")
        .interaction(&[ANTHEM])
        .battlefield(P0, &[SERPENT, GROUND])
        .battlefield(P1, &[ANTHEM])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            // The other creature and Done.
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(GROUND),
            TO_MAIN,
            ME.tapped(SERPENT, 0),
            THEM.controls(ANTHEM, 1),
            THEM.life(18),
        ]),
    Scenario::new("one enchantment lets one of two Floodtide Serpents attack")
        .interaction(&[ANTHEM])
        .battlefield(P0, &[SERPENT, SERPENT, ANTHEM])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SERPENT),
            TO_MAIN,
            ME.tapped(SERPENT, 1),
            ME.has(Zone::Hand, ANTHEM, 1),
            THEM.life(16),
        ]),
    Scenario::new("two Floodtide Serpents return two enchantments")
        .interaction(&[ANTHEM, PROPAGANDA])
        .battlefield(P0, &[SERPENT, SERPENT, ANTHEM, PROPAGANDA])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SERPENT),
            ME.attacks_with(SERPENT),
            ME.chooses(RETURNS, ANTHEM),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.has(Zone::Hand, ANTHEM, 1),
            ME.has(Zone::Hand, PROPAGANDA, 1),
            ME.attacking(SERPENT, 2),
            TO_MAIN,
            THEM.life(12),
        ]),
    Scenario::new("Floodtide Serpent pays Propaganda's mana and returns an enchantment")
        .interaction(&[ANTHEM, PROPAGANDA])
        .battlefield(P0, &[SERPENT, ANTHEM, ISLAND, ISLAND])
        .battlefield(P1, &[PROPAGANDA])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SERPENT),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.tapped(ISLAND, 2),
            ME.has(Zone::Hand, ANTHEM, 1),
            TO_MAIN,
            THEM.life(16),
        ]),
    Scenario::new(
        "a borrowed enchantment that pays for Floodtide Serpent goes to its owner's hand",
    )
    .interaction(&[TREASON, UNRAVELER])
    .hand(P0, &[TREASON])
    .battlefield(P0, &[SERPENT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[UNRAVELER])
    .actions(&[
        ME.casts(TREASON),
        ME.targets(UNRAVELER),
        Resolve,
        TO_COMBAT,
        ME.passes(),
        ME.attacks_with(SERPENT),
        ME.done_attacking(),
        advance_to(1, TurnStep::DeclareAttackers),
        THEM.has(Zone::Hand, UNRAVELER, 1),
        TO_MAIN,
        THEM.life(16),
    ]),
    Scenario::new("an attacking enchantment creature may pay for Floodtide Serpent")
        .interaction(&[UNRAVELER])
        .battlefield(P0, &[SERPENT, UNRAVELER])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SERPENT),
            ME.attacks_with(UNRAVELER),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.has(Zone::Hand, UNRAVELER, 1),
            ME.attacking(SERPENT, 1),
            TO_MAIN,
            THEM.life(16),
        ]),
];

/// "Whenever Brimaz blocks a creature, create a ... token ... that's blocking that creature." The
/// token enters blocking though Brimaz has left, and blocks nothing once the attacker has
/// (see CR 509.4a).
const BLOCKING_TOKEN: &[Scenario] = &[
    Scenario::new("Brimaz, King of Oreskos and its token both block the attacker")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BRIMAZ])
        .battlefield(P1, &[SERPENT, ANTHEM])
        .interaction(&[SERPENT, ANTHEM])
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            THEM.attacks_with(SERPENT),
            ME.chooses(BLOCK, BRIMAZ),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            // The block it was never declared for triggers nothing.
            stack(0),
            ME.controls(CAT, 1),
            ME.tapped(CAT, 0),
            THEM.passes(),
            THEM.chooses(DecisionKind::DamageDivision, CAT),
            TO_MAIN,
            // The 3 damage of Brimaz and the 1 of the token destroy the 4/4.
            THEM.has(Zone::Graveyard, SERPENT, 1),
            ME.controls(CAT, 0),
            ME.life(20),
        ]),
    Scenario::new("Gloom Sower becomes blocked by Brimaz, King of Oreskos and by its token")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[SOWER])
        .battlefield(P0, &[BRIMAZ])
        .battlefield(P1, &[SOWER])
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            THEM.attacks_with(SOWER),
            ME.chooses(BLOCK, BRIMAZ),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(2),
            // Brimaz's ability, then the Sower's for the token it made, then the Sower's own.
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.life(16),
            THEM.life(24),
        ]),
    Scenario::new("Brimaz, King of Oreskos's token blocks nothing once the attacker has left")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[UNSUMMON])
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[BRIMAZ, ISLAND])
        .battlefield(P1, &[BEARS])
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            ME.passes(),
            ME.chooses(BLOCK, BRIMAZ),
            advance_to(1, TurnStep::DeclareBlockers),
            THEM.passes(),
            ME.casts(UNSUMMON),
            ME.targets(BEARS),
            // The ability resolves too, since neither player can do anything more.
            Resolve,
            ME.controls(CAT, 1),
            TO_MAIN,
            ME.controls(CAT, 1),
            ME.life(20),
        ]),
    Scenario::new("Brimaz, King of Oreskos's token blocks though Brimaz has left")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[UNSUMMON])
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[BRIMAZ, ISLAND])
        .battlefield(P1, &[GROUND])
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(GROUND),
            ME.passes(),
            ME.chooses(BLOCK, BRIMAZ),
            advance_to(1, TurnStep::DeclareBlockers),
            THEM.passes(),
            ME.casts(UNSUMMON),
            ME.targets(BRIMAZ),
            Resolve,
            TO_MAIN,
            // The 2/1 and the 1/1 token destroy each other.
            THEM.has(Zone::Graveyard, GROUND, 1),
            ME.controls(CAT, 0),
            ME.life(20),
        ]),
];

/// "Tromokratis has hexproof unless it's attacking or blocking." It has it again once combat ends.
const HEXPROOF_AT_REST: &[Scenario] = &[
    Scenario::new("an opponent can target Tromokratis while it attacks")
        .interaction(&[UNSUMMON])
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[KRAKEN])
        .battlefield(P1, &[ISLAND])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(KRAKEN),
            // Its one target is chosen unasked, and it resolves at once.
            THEM.casts(UNSUMMON),
            ME.has(Zone::Hand, KRAKEN, 1),
        ]),
    Scenario::new("an opponent can target Tromokratis while it blocks")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[UNSUMMON])
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[KRAKEN])
        .battlefield(P1, &[ISLAND, GROUND])
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            THEM.attacks_with(GROUND),
            THEM.passes(),
            ME.chooses(BLOCK, KRAKEN),
            advance_to(1, TurnStep::DeclareBlockers),
            THEM.casts(UNSUMMON),
            THEM.targets(KRAKEN),
            Resolve,
            ME.has(Zone::Hand, KRAKEN, 1),
        ]),
    Scenario::new("an opponent's spell has only another creature to target beside Tromokratis")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[UNSUMMON])
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[KRAKEN, GROUND])
        .battlefield(P1, &[ISLAND])
        .actions(&[
            THEM.casts(UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, GROUND, 1),
            ME.controls(KRAKEN, 1),
        ]),
];

/// "Tromokratis can't be blocked unless all creatures defending player controls block it."
const ALL_BLOCK: &[Scenario] = &[
    Scenario::new("every creature of the defending player blocks Tromokratis")
        .battlefield(P0, &[KRAKEN])
        .battlefield(P1, &[GROUND, BEARS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(KRAKEN),
            THEM.chooses(BLOCK, GROUND),
            // Once one of them blocks, the other has to, unasked.
            ME.chooses(DecisionKind::DamageDivision, GROUND),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            TO_MAIN,
            THEM.has(Zone::Graveyard, GROUND, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("a tapped creature keeps the others from blocking Tromokratis")
        .battlefield(P0, &[KRAKEN])
        .permanents(
            P1,
            &[Permanent::new(GROUND).tapped(), Permanent::new(BEARS)],
        )
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(KRAKEN),
            TO_MAIN,
            THEM.life(12),
        ]),
    Scenario::new("a lone creature blocks Tromokratis")
        .battlefield(P0, &[KRAKEN])
        .battlefield(P1, &[BEARS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(KRAKEN),
            THEM.chooses(BLOCK, BEARS),
            TO_MAIN,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("a creature that blocks another attacker keeps Tromokratis from being blocked")
        .battlefield(P0, &[KRAKEN, GROUND])
        .battlefield(P1, &[BEARS, BEARS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(KRAKEN),
            ME.attacks_with(GROUND),
            THEM.chooses(BLOCK, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, GROUND),
            // The other one can block the 2/1 too, and nothing else.
            THEM.answers(BLOCK, Pick::Done),
            TO_MAIN,
            ME.has(Zone::Graveyard, GROUND, 1),
            THEM.life(12),
        ]),
    POD.titled("only the creatures of the player Tromokratis attacks have to block it")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[KRAKEN])
        .battlefield(P1, &[GROUND])
        .battlefield(P2, &[BEARS])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .library(P2, &[PLAINS, PLAINS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(KRAKEN),
            attacks(ME, Player(P1)),
            THEM.chooses(BLOCK, GROUND),
            TO_MAIN,
            THEM.has(Zone::Graveyard, GROUND, 1),
            THEM.life(40),
            Player(P2).controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SERPENT, RETURN_TO_ATTACK),
    (BRIMAZ, BLOCKING_TOKEN),
    (KRAKEN, ALL_BLOCK),
    (KRAKEN, HEXPROOF_AT_REST),
];
