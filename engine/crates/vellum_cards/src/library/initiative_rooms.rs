//! Who the initiative's cards see as its holder. An attack on the holder is an attack on that
//! player and not on a planeswalker of theirs ([CR 508.6]), and a commander that Dungeon Delver
//! grants its ability to has each room of its controller's dungeons trigger once more.
//!
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086

use vellum_card::PlayerDesignation;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ACERERAK: &str = names::ACERERAK_THE_ARCHLICH;
const DELVER: &str = names::DUNGEON_DELVER;
const HAMA: &str = names::HAMA_PASHAR_RUIN_SEEKER;
const DISPUTE: &str = names::LOOT_DISPUTE;
const SWEEP: &str = names::UNDERCELLAR_SWEEP;
const TOME: &str = names::SAREVOKS_TOME;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const TOMB: &str = names::TOMB_OF_ANNIHILATION;
const COMMANDER: &str = props::VANILLA.card;
const OTHER_COMMANDER: &str = props::FLIER.card;
const BLOCKER: &str = props::FLIER.card;
const WALKER: &str = props::PLANESWALKER.card;
const TREASURE: &str = "Treasure Token";
const SOLDIER: &str = "Soldier Token";

const fn loyal(card: &'static str, loyalty: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::Loyalty, loyalty)
}

/// Player 1 casts Sarevok's Tome on their turn, taking the initiative, and player 0 then comes to
/// attack on theirs.
const HELD: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P1, &[TOME])
    .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .permanents(P1, &[loyal(WALKER, 5)])
    .library(P0, &[ISLAND; 5])
    .library(P1, &[ISLAND; 5]);

const THEY_TAKE_IT: [Action; 7] = [
    THEM.casts(TOME),
    Resolve,
    Resolve,
    Resolve,
    Resolve,
    THEM.picks_up_to(ISLAND),
    advance_to(3, TurnStep::BeginningOfCombat),
];

const fn after_they_take_it<const N: usize, const M: usize>(rest: [Action; N]) -> [Action; M] {
    let mut all = [Resolve; M];
    let mut at = 0;
    while at < THEY_TAKE_IT.len() {
        all[at] = THEY_TAKE_IT[at];
        at += 1;
    }
    let mut next = 0;
    while next < N {
        all[at + next] = rest[next];
        next += 1;
    }
    all
}

const AT_THE_PLAYER: Action = ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer);
const AT_THE_WALKER: Action = ME.chooses(DecisionKind::AttackTarget, WALKER);

const DISPUTES: &[Scenario] = &[
    HELD.titled("Loot Dispute makes a Treasure for attacking the player with the initiative")
        .interaction(&[TOME])
        .battlefield(P0, &[DISPUTE, COMMANDER])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BLOCKER])
        // The attacker is blocked, so it deals no combat damage that would take the
        // initiative.
        .actions(&[
            THEM.casts(TOME),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            THEM.picks_up_to(ISLAND),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COMMANDER),
            AT_THE_PLAYER,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            advance_to(3, TurnStep::PostcombatMain),
            ME.designation(PlayerDesignation::Initiative, false),
        ]),
    HELD.titled("Loot Dispute makes nothing for attacking that player's planeswalker")
        .interaction(&[TOME])
        .battlefield(P0, &[DISPUTE, COMMANDER])
        .actions(&{
            const ALL: [Action; 12] = after_they_take_it([
                ME.passes(),
                ME.attacks_with(COMMANDER),
                AT_THE_WALKER,
                stack(0),
                ME.controls(TREASURE, 0),
            ]);
            ALL
        }),
];

const SWEEPS: &[Scenario] = &[
    HELD.titled("Undercellar Sweep makes two attacking Soldiers against the initiative's holder")
        .interaction(&[TOME])
        .battlefield(P0, &[SWEEP, COMMANDER])
        .actions(&{
            const ALL: [Action; 15] = after_they_take_it([
                ME.passes(),
                ME.attacks_with(COMMANDER),
                AT_THE_PLAYER,
                stack(1),
                Resolve,
                AT_THE_PLAYER,
                AT_THE_PLAYER,
                ME.controls(SOLDIER, 2),
            ]);
            ALL
        }),
    HELD.titled("Undercellar Sweep does nothing for an attack on the holder's planeswalker")
        .interaction(&[TOME])
        .battlefield(P0, &[SWEEP, COMMANDER])
        .actions(&{
            const ALL: [Action; 12] = after_they_take_it([
                ME.passes(),
                ME.attacks_with(COMMANDER),
                AT_THE_WALKER,
                stack(0),
                ME.controls(SOLDIER, 0),
            ]);
            ALL
        }),
];

/// Player 0 casts Acererak, who ventures into the Tomb of Annihilation: Trapped Entry has each
/// player lose 1 life each time it triggers.
const DELVING: Scenario = Scenario::new("delving")
    .format(GameFormat::Commander)
    .commander(P0, COMMANDER)
    .command_zone(P1, &[OTHER_COMMANDER])
    .hand(P0, &[ACERERAK])
    .library(P0, &[ISLAND; 3])
    .library(P1, &[ISLAND; 3]);

const fn choose(name: &'static str) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Named { name })
}

const DELVERS: &[Scenario] = &[
    DELVING
        .titled("Dungeon Delver's commander has Trapped Entry trigger twice")
        .interaction(&[ACERERAK])
        .battlefield(P0, &[DELVER, COMMANDER, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(ACERERAK),
            Resolve,
            Resolve,
            choose(TOMB),
            Resolve,
            Resolve,
            stack(0),
            ME.life(38),
            THEM.life(38),
        ]),
    DELVING
        .titled("Dungeon Delver does nothing while its commander is not on the battlefield")
        .interaction(&[ACERERAK])
        .command_zone(P0, &[COMMANDER])
        .battlefield(P0, &[DELVER, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(ACERERAK),
            Resolve,
            Resolve,
            choose(TOMB),
            Resolve,
            stack(0),
            ME.life(39),
        ]),
    DELVING
        .titled("Dungeon Delver and Hama Pashar together have a room trigger three times")
        .interaction(&[ACERERAK, HAMA])
        .battlefield(P0, &[DELVER, COMMANDER, HAMA, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(ACERERAK),
            Resolve,
            Resolve,
            choose(TOMB),
            Resolve,
            Resolve,
            Resolve,
            stack(0),
            ME.life(37),
            THEM.life(37),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(DELVER, DELVERS), (DISPUTE, DISPUTES), (SWEEP, SWEEPS)];
