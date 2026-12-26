//! "Creatures your opponents control block this turn if able, and you choose how those creatures
//! block" ([`vellum_card::Governed::ChooseBlocks`], [CR 509.1a]), and a rule for the player that an
//! attacking creature attacks ([`vellum_card::Players::DefendingPlayer`], [CR 508.5]).
//!
//! [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const CHIEF: &str = names::BRUTAL_HORDECHIEF;
const DRAGON: &str = names::WARDSCALE_DRAGON;
const ANGEL: &str = names::ARCHANGEL_OF_TITHES;
const MOTHER: &str = names::MOTHER_OF_RUNES;
const GROUND: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const FLASH: &str = props::FLASH_CREATURE.card;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// The Hordechief's controller activates its second ability in their main phase and moves to
/// combat.
const COMMANDED: [Action; 4] = [
    ME.activates(CHIEF, 1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
];

/// Two creatures attacked, so the Hordechief triggered twice, and its controller orders the two.
const ORDERED: Action = ME.answers(
    DecisionKind::TriggerOrder,
    Pick::Trigger {
        card: CHIEF,
        ability: 0,
    },
);

const CHOSEN: &[Scenario] = &[
    Scenario::new("Brutal Hordechief's controller chooses which attacker a creature blocks")
        .battlefield(P0, &[CHIEF, GROUND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            COMMANDED[0],
            COMMANDED[1],
            COMMANDED[2],
            COMMANDED[3],
            ME.attacks_with(CHIEF),
            ME.attacks_with(GROUND),
            ORDERED,
            // The one creature has to block, so only what it blocks is asked.
            ME.chooses(DecisionKind::BlockTarget, GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            // One life for each attacker, and the damage of the one that isn't blocked.
            THEM.life(15),
            ME.life(22),
            ME.has(Zone::Graveyard, GROUND, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("a creature that enters after Brutal Hordechief's ability resolved must block")
        .battlefield(P0, &[CHIEF, GROUND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[FLASH])
        .actions(&[
            COMMANDED[0],
            COMMANDED[1],
            COMMANDED[2],
            COMMANDED[3],
            THEM.casts(FLASH),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
        ]),
    Scenario::new("a player refuses to pay for the block Brutal Hordechief's controller chose")
        .interaction(&[ANGEL])
        .battlefield(P0, &[CHIEF, ANGEL, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GROUND, SWAMP])
        .actions(&[
            COMMANDED[0],
            COMMANDED[1],
            COMMANDED[2],
            COMMANDED[3],
            ME.attacks_with(CHIEF),
            ME.attacks_with(ANGEL),
            ORDERED,
            ME.chooses(DecisionKind::Blocker, GROUND),
            THEM.answers(DecisionKind::YesNo, Pick::No),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(12),
            THEM.tapped(SWAMP, 0),
        ]),
    Scenario::new("a player pays for the block Brutal Hordechief's controller chose")
        .interaction(&[ANGEL])
        .battlefield(P0, &[CHIEF, ANGEL, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GROUND, SWAMP])
        .actions(&[
            COMMANDED[0],
            COMMANDED[1],
            COMMANDED[2],
            COMMANDED[3],
            ME.attacks_with(CHIEF),
            ME.attacks_with(ANGEL),
            ORDERED,
            ME.chooses(DecisionKind::Blocker, GROUND),
            THEM.answers(DecisionKind::YesNo, Pick::Yes),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            THEM.tapped(SWAMP, 1),
        ]),
    Scenario::new("each player attacked loses the life of the creatures that attacked them")
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[props::FLIER.card])
        .command_zone(P1, &[props::FLIER.card])
        .command_zone(P2, &[props::FLIER.card])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .library(P2, &[PLAINS, PLAINS])
        .battlefield(P0, &[CHIEF, GROUND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHIEF),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            ME.attacks_with(GROUND),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            ORDERED,
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(36),
            Player(P2).life(37),
            ME.life(42),
        ]),
];

const fn can_cast(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P1,
        zone: Zone::Hand,
        card: FLASH,
        available,
    })
}

const LOCKED: &[Scenario] = &[
    Scenario::new("the defending player can't cast spells while Wardscale Dragon attacks")
        .interaction(&[MOTHER])
        .battlefield(P0, &[DRAGON])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, MOTHER])
        .hand(P1, &[FLASH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            can_cast(true),
            THEM.passes(),
            ME.attacks_with(DRAGON),
            // Mother of Runes's ability may still be activated, so the player gets priority.
            can_cast(false),
            THEM.passes(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.passes(),
            THEM.casts(FLASH),
        ]),
    Scenario::new("the defending player can cast spells while another creature attacks")
        .battlefield(P0, &[DRAGON, GROUND])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[FLASH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            THEM.casts(FLASH),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CHIEF, CHOSEN), (DRAGON, LOCKED)];
