//! Attackers told apart by whom they attack, by who else attacks and by who chose them: a stolen
//! creature that only its owner may block ([`vellum_card::BlockedBy::UnlessAttackingOwner`]), a
//! creature that died attacking or blocking alone ([`vellum_card::Condition::FoughtAlone`]), a
//! combat in which only the chosen creatures attack ([`vellum_card::KeywordEffect::CombatOnly`]),
//! and what players may attack after they drew a card or while one creature is the limit.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::library::multiplayer::attacks;
use crate::names;

const BAT: &str = names::ACES_BASEBALL_BAT;
const PILOT: &str = names::BECOME_THE_PILOT;
const JUDOON: &str = names::JUDOON_ENFORCERS;
const NIGHT: &str = names::LAST_NIGHT_TOGETHER;
const DOCTOR: &str = names::THE_SECOND_DOCTOR;
const WITNESS: &str = names::THIJARIAN_WITNESS;

/// A 2/2, a 2/1, a 3/3, a 1/2 legend whose ability nothing here uses, and a 1/4 flier that is
/// every creature type, a Dalek too.
const BEARS: &str = names::GRIZZLY_BEARS;
const SAMBAR: &str = names::WETLAND_SAMBAR;
const GIANT: &str = names::HILL_GIANT;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const CHANGELING: &str = names::MISTWALKER;
const ALARM: &str = names::RAISE_THE_ALARM;
const SIEGE: &str = names::INVASION_OF_ZENDIKAR;
const SOLDIER: &str = "Soldier Token";
const CLUE: &str = "Clue Token";

const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

const BLOCK: DecisionKind = DecisionKind::Blocker;
const THIRD: Player = Player(P2);

/// Three players, each with cards to draw.
const TABLE: Scenario = Scenario::new("table")
    .seats(3)
    .library(P0, &[PLAINS; 6])
    .library(P1, &[ISLAND; 6])
    .library(P2, &[FOREST; 6]);

const DALEK_BLOCKS: &[Scenario] = &[
    Scenario::new("a creature that is every type must block the attacker with the Bat")
        .interaction(&[REKI, CHANGELING])
        .battlefield(P0, &[BAT, REKI, PLAINS])
        .battlefield(P1, &[CHANGELING, BEARS])
        .actions(&[
            ME.activates(BAT, 3),
            Resolve,
            ME.pt(REKI, 4, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(REKI),
            // Nobody may finish the declaration before the Dalek blocks.
            THEM.deciding(BLOCK, 2),
            THEM.chooses(BLOCK, CHANGELING),
            THEM.deciding(BLOCK, 2),
            THEM.answers(BLOCK, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, CHANGELING, 1),
            ME.controls(REKI, 1),
            THEM.life(20),
        ]),
    Scenario::new("a creature that is no Dalek need not block the attacker with the Bat")
        .battlefield(P0, &[BAT, BEARS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.activates(BAT, 4),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.deciding(BLOCK, 2),
            THEM.answers(BLOCK, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
];

/// The stolen Bears are P1's.
const OWNER_BLOCKS: &[Scenario] = &[
    TABLE
        .titled("a stolen creature with Become the Pilot can't be blocked by a third player")
        .hand(P0, &[PILOT])
        .battlefield(P0, &[ISLAND; 5])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GIANT])
        .actions(&[
            ME.casts(PILOT),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.pt(BEARS, 4, 4),
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            THIRD.done_attacking(),
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            attacks(ME, THIRD),
            advance_to(4, TurnStep::PostcombatMain),
            THIRD.life(16),
            THEM.life(20),
        ]),
    TABLE
        .titled("a stolen creature with Become the Pilot can be blocked by its owner")
        .hand(P0, &[PILOT])
        .battlefield(P0, &[ISLAND; 5])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            ME.casts(PILOT),
            ME.targets(BEARS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            attacks(ME, THEM),
            THEM.chooses(BLOCK, GIANT),
            advance_to(4, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.life(20),
            ME.controls(BEARS, 1),
        ]),
];

const ONE_ATTACKER: &[Scenario] = &[TABLE
    .titled("each opponent attacks Judoon Enforcers' controller with one creature")
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P1, &[BEARS, SAMBAR])
    .battlefield(P2, &[GIANT])
    .permanents(P0, &[Permanent::new(JUDOON).tapped()])
    .actions(&[
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(BEARS),
        attacks(THEM, ME),
        // The third player is all that is left to attack, so nothing is asked.
        THEM.attacks_with(SAMBAR),
        THIRD.answers(BLOCK, Pick::Done),
        advance_to(2, TurnStep::PostcombatMain),
        ME.life(18),
        THIRD.life(18),
        advance_to(3, TurnStep::BeginningOfCombat),
        THIRD.passes(),
        THIRD.attacks_with(GIANT),
        attacks(THIRD, ME),
        advance_to(3, TurnStep::PostcombatMain),
        ME.life(15),
    ])];

const CHOSEN_ATTACK: &[Scenario] = &[
    Scenario::new("only the creatures chosen by Last Night Together attack in the added combat")
        .hand(P0, &[NIGHT])
        .permanents(
            P0,
            &[
                Permanent::new(BEARS).tapped(),
                Permanent::new(SAMBAR).sick(),
                Permanent::new(GIANT),
            ],
        )
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .actions(&[
            ME.casts(NIGHT),
            ME.targets(BEARS),
            ME.targets(SAMBAR),
            Resolve,
            ME.tapped(BEARS, 0),
            ME.pt(BEARS, 4, 4),
            ME.pt(SAMBAR, 4, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The two chosen creatures and the end of the declaration, without Hill Giant.
            ME.deciding(DecisionKind::Attacker, 3),
            ME.attacks_with(BEARS),
            ME.attacks_with(SAMBAR),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.tapped(BEARS, 0),
            // The turn's own combat, in which any creature may attack.
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.life(12),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 4),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(9),
        ]),
    // The opponent's creature is chosen, untapped and strengthened, and attacks nobody.
    Scenario::new("Last Night Together may choose a creature of each player")
        .hand(P0, &[NIGHT])
        .battlefield(
            P0,
            &[BEARS, GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST],
        )
        .permanents(P1, &[Permanent::new(SAMBAR).tapped()])
        .actions(&[
            ME.casts(NIGHT),
            ME.targets(BEARS),
            ME.targets(SAMBAR),
            Resolve,
            THEM.tapped(SAMBAR, 0),
            THEM.pt(SAMBAR, 4, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(BEARS),
            THEM.answers(BLOCK, Pick::Done),
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.life(16),
        ]),
];

const ONE_DECLINES: &[Scenario] = &[
    TABLE
        .titled("only the opponent who drew for The Second Doctor can't attack its controller")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOCTOR])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            THEM.no(),
            THIRD.yes(),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 1),
            // The draw of their own turn alone.
            THEM.has_cards(Zone::Hand, 1),
            THIRD.has_cards(Zone::Hand, 1),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            attacks(THEM, ME),
            ME.answers(BLOCK, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(17),
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            // The other opponent is the only one the Bears can attack, so nothing is asked.
            THIRD.attacks_with(BEARS),
            advance_to(3, TurnStep::PostcombatMain),
            ME.life(17),
            THEM.life(18),
        ]),
    // The opponent protects the Siege, and "each opponent who does" is not its controller.
    Scenario::new("a player who drew for their own Second Doctor can still attack their battle")
        .interaction(&[SIEGE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOCTOR, BEARS])
        .permanents(
            P0,
            &[Permanent::new(SIEGE).counters(CounterKind::Defense, 3)],
        )
        .library(P0, &[PLAINS; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            THEM.no(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 2),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.chooses(DecisionKind::AttackTarget, SIEGE),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            ME.counters(SIEGE, CounterKind::Defense, 1),
            THEM.life(20),
        ]),
];

const DIED_ALONE: &[Scenario] = &[
    Scenario::new("the only attacker and the only blocker each leave Thijarian Witness a Clue")
        .battlefield(P0, &[WITNESS, BEARS])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            THEM.chooses(BLOCK, SAMBAR),
            ME.chooses(DecisionKind::TriggerOrder, WITNESS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, SAMBAR, 1),
            ME.controls(CLUE, 2),
        ]),
    // The attacker is one of two, and the blocker blocks alone.
    Scenario::new("one of two attackers dies unseen by Thijarian Witness")
        .battlefield(P0, &[WITNESS, BEARS, GIANT])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(BLOCK, SAMBAR),
            THEM.chooses(DecisionKind::BlockTarget, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, SAMBAR, 1),
            ME.controls(CLUE, 1),
            THEM.life(17),
        ]),
    // A token is gone before it could be exiled, and its death is still seen.
    Scenario::new("a token that dies attacking alone leaves Thijarian Witness a Clue")
        .interaction(&[ALARM])
        .hand(P0, &[ALARM])
        .battlefield(P0, &[WITNESS])
        .permanents(P0, &[Permanent::token(SOLDIER)])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SOLDIER),
            ME.done_attacking(),
            THEM.chooses(BLOCK, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(SOLDIER, 0),
            ME.controls(CLUE, 1),
            THEM.controls(GIANT, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BAT, DALEK_BLOCKS),
    (PILOT, OWNER_BLOCKS),
    (JUDOON, ONE_ATTACKER),
    (NIGHT, CHOSEN_ATTACK),
    (DOCTOR, ONE_DECLINES),
    (WITNESS, DIED_ALONE),
];
