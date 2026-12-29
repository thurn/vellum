//! Short scenarios from the middle of seeded pool games. The game supplies a position,
//! then all three engines start afresh from the same description of it (§17.2).

use vellum_card::{Subtype, Types};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Choice, DecisionKind, Format, GameTable, Outcome, Profile, Replay, Scratch, Slot, StallReason,
    State, Step, Stops, TurnStep, Zone, ZoneKey, apply, next,
};
use vellum_kernel::state::Flag;
use vellum_scenario::{Counters, LayoutComparison, P0, Permanent, PlayerSetup, Scenario};

use crate::CARDS;
use crate::decks::pool_deck;
use crate::generate::{Script, TURN, leak, play, triggers_before_main};

/// The state on either side of the call to `next` that offered quiet priority.
/// Exhaustive search widens the earlier state and asks again in the large layout.
pub struct PoolPosition {
    pub table: GameTable,
    pub before: State,
    pub state: State,
    pub choices: Vec<u16>,
    rng: SplitMix64,
}

/// The extra check made at each step by the exhaustive search.
pub type Check = fn(&GameTable, &State) -> Result<(), String>;

/// Play to the active player's first quiet main phase priority on or after the chosen
/// turn. With a check, also compare the two layouts at every decision along the way.
pub fn pool_position(seed: u64, check: Option<Check>) -> Result<Option<PoolPosition>, String> {
    let decks = [pool_deck(seed), pool_deck(seed.wrapping_add(1 << 32))];
    let table = GameTable::new(
        Format::constructed(),
        &CARDS,
        decks.each_ref().map(Vec::as_slice),
    )
    .map_err(|e| format!("pool seed {seed}: {e:?}"))?;
    // Stop even at questions with one answer so the choices replay in the shrinking fuzzer.
    let profile = Profile {
        stops: Stops::Forced,
        ..Profile::EXACT
    };
    let mut state: State =
        State::new(&table, seed, profile).map_err(|e| format!("pool seed {seed}: {e:?}"))?;
    let mut rng = SplitMix64::new(seed);
    let turn = 3 + u16::try_from(rng.below(6)).expect("a turn");
    let mut comparison = check.map(|check| (check, LayoutComparison::new(&state, &table)));
    let mut scratch = Scratch::new();
    let mut choices = Vec::new();
    loop {
        let before = state;
        let step = next(&mut state, &table, &mut scratch, &mut Replay);
        if state.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
            return Ok(None);
        }
        let failed = |why: String| format!("pool seed {seed}, choices {choices:?}: {why}");
        if let Some((check, layouts)) = &mut comparison {
            check(&table, &state).map_err(failed)?;
            layouts.check_next(&state, &step).map_err(failed)?;
        }
        let Step::Decide(d) = step else {
            return Ok(None);
        };
        if d.is_empty() {
            return Err(failed(format!("no candidates for {d:?}")));
        }
        let at = state.turn();
        if d.kind == DecisionKind::Priority
            && d.player == at.active()
            && state.stack().is_empty()
            && matches!(
                at.step(),
                TurnStep::PrecombatMain | TurnStep::PostcombatMain
            )
            && at.number() >= turn
        {
            return Ok(Some(PoolPosition {
                table,
                before,
                state,
                choices,
                rng,
            }));
        }
        let choice = Choice::at(rng.below(d.len() as u64));
        choices.push(choice.index());
        if let Some((_, layouts)) = &mut comparison {
            layouts.apply(choice);
        }
        apply(&mut state, &table, &mut scratch, &mut Replay, choice);
    }
}

/// Keep the parts of a two-player pool position a standalone scenario can describe.
/// Attachments, damage, temporary effects and links to other cards do not carry over.
pub fn project(t: &GameTable, s: &State, seed: u64) -> Option<Scenario> {
    let mut scenario = Scenario::new("")
        .seed(seed)
        .at(TURN, P0, TurnStep::PrecombatMain);
    let mut nonland = false;
    let name = |slot| s.definition_name(t, slot);
    for (i, p) in s.players_in_turn_order(s.players()).enumerate() {
        let mut permanents = Vec::new();
        for &slot in s.battlefield() {
            let object = s.object(slot);
            if s.controller(slot) != p || object.flags().has(Flag::Copy) {
                continue;
            }
            let definition = s.definition(slot);
            let face = definition.face(t);
            if definition.subtypes(t).contains(t.subtypes(), Subtype::Aura)
                || triggers_before_main(face)
            {
                continue;
            }
            nonland |= !face.types.contains(Types::LAND);
            permanents.push(Permanent {
                face: object.face(),
                tapped: object.is_tapped(),
                token: object.is_token_permanent(),
                counters: s
                    .counters(slot)
                    .iter()
                    .next()
                    .map(|(kind, count)| Counters { kind, count }),
                ..Permanent::new(name(slot))
            });
        }
        let zone = |zone| {
            let slots = s.zone(ZoneKey::Of(p, zone));
            leak(
                Slot::all()
                    .filter(|&slot| slots.contains(slot))
                    .map(name)
                    .collect(),
            )
        };
        // The state lists both piles bottom first. Setup lists them top first.
        let pile = |slots: &[Slot]| leak(slots.iter().rev().copied().map(name).collect());
        let library = s.library(p);
        scenario.setup.players[i] = PlayerSetup {
            life: s.player(p).life(),
            counters: leak(
                s.player_counters(p)
                    .map(|(kind, count)| Counters { kind, count })
                    .collect(),
            ),
            hand: zone(Zone::Hand),
            library: pile(&library[library.len().saturating_sub(10)..]),
            graveyard: pile(s.graveyard(p)),
            exile: zone(Zone::Exile),
            permanents: leak(permanents),
            ..PlayerSetup::NEW
        };
    }
    nonland.then(|| {
        scenario.name = String::leak(format!("Window {seed}"));
        scenario
    })
}

/// Try exactly `count` consecutive seeds. A game can end before the chosen turn,
/// leave only lands, or give a script the strict runner refuses.
pub fn scenarios(count: usize, seed: u64) -> Vec<Scenario> {
    (0..count as u64)
        .filter_map(|offset| {
            let seed = seed.wrapping_add(offset);
            let game = pool_position(seed, None).unwrap_or_else(|why| panic!("{why}"))?;
            let setup = project(&game.table, &game.state, seed)?;
            play(game.rng, &setup, Script::Window)
        })
        .collect()
}
