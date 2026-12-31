//! End-to-end deterministic integration tests for 1,000,000+ tokens, 64-bit quantities,
//! big mana / big X, Storm / `CopySpell`, and non-token trigger storms using real cards
//! from [`CARDS`].

use crate::fixtures::formats::COMMANDER_FORMAT;
use vellum_card::CounterKind;
use vellum_cards::{CARDS, names};
use vellum_engine::bitboard::Bitboard;
use vellum_engine::card::{Castings, ManaColor, Words};
use vellum_engine::event::{Event, Sink};
use vellum_engine::ids::{LargeCardIx, LargeSlot, Seat, SlotId};
use vellum_engine::query::Copiable;
use vellum_engine::stacks::{Batch, TriggerBatch as _};
use vellum_engine::state::{AbilityRef, PendingTrigger, TriggerInfo};
use vellum_engine::zone::Place;
use vellum_engine::{
    Choice, Decision, DecisionKind, Format, GameTable, Large, Opt, Profile, Replay, Scratch, State,
    Step, TurnStep, Zone, apply, check_references, next, rederive,
};
use vellum_kernel::trackers::Count;

pub(crate) fn large_game(
    p0_cards: &[(u8, &'static str)],
    p1_cards: &[(u8, &'static str)],
) -> (GameTable, State<Large>) {
    let t = GameTable::new(Format::constructed(), &CARDS, [p0_cards, p1_cards]).unwrap();
    let s = first_main(&t);
    (t, s)
}

/// A game of `t` at player 0's first precombat main phase.
pub(crate) fn first_main(t: &GameTable) -> State<Large> {
    let mut s = State::<Large>::deal(t, 7, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    loop {
        match next(&mut s, t, &mut x, &mut Replay) {
            Step::Decide(d)
                if d.kind == DecisionKind::Priority
                    && d.player == Seat::P0
                    && s.turn().active() == Seat::P0
                    && s.turn().step() == TurnStep::PrecombatMain =>
            {
                break;
            }
            Step::Decide(_) => apply(&mut s, t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
    s
}

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    let mut x = Scratch::new();
    match next(s, t, &mut x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("unexpected game over: {o:?}"),
    }
}

pub(crate) fn options(d: &Decision<Large>) -> impl Iterator<Item = Opt<Large>> + '_ {
    d.candidates.options()
}

pub(crate) fn choose(
    t: &GameTable,
    s: &mut State<Large>,
    d: &Decision<Large>,
    pred: impl FnMut(Opt<Large>) -> bool,
) {
    let idx = options(d).position(pred).unwrap_or_else(|| {
        let opts: Vec<_> = options(d).collect();
        panic!(
            "matching option in {:?} for {:?}: {opts:?}",
            d.kind, d.player
        );
    });
    let mut x = Scratch::new();
    apply(s, t, &mut x, &mut Replay, Choice(idx as u16));
}

fn pass_priority(t: &GameTable, s: &mut State<Large>) -> Step<Large> {
    let mut x = Scratch::new();
    match next(s, t, &mut x, &mut Replay) {
        Step::Decide(d) => {
            if d.kind == DecisionKind::Priority {
                let pass = options(&d)
                    .position(|opt| matches!(opt, Opt::Pass))
                    .expect("pass option");
                apply(s, t, &mut x, &mut Replay, Choice(pass as u16));
            } else {
                apply(s, t, &mut x, &mut Replay, Choice(0));
            }
            Step::Decide(d)
        }
        Step::Over(o) => Step::Over(o),
    }
}

fn resolve_stack(t: &GameTable, s: &mut State<Large>) {
    let mut steps = 0u32;
    while !s.stack().is_empty() || !s.triggers().is_empty() {
        steps += 1;
        assert!(steps < 500, "stack did not drain within 500 steps");
        if let Step::Over(o) = pass_priority(t, s) {
            panic!("unexpected game over while resolving stack: {o:?}");
        }
    }
}

pub(crate) fn put_card(
    t: &GameTable,
    s: &mut State<Large>,
    owner: Seat,
    name: &str,
    to: Zone,
) -> LargeSlot {
    let slot = s
        .library(owner)
        .iter()
        .copied()
        .chain(s.hand_by_definition(owner).iter().copied())
        .find(|&slot| s.definition_name(t, slot) == name)
        .unwrap_or_else(|| panic!("{name} in {owner:?}'s library or hand"));
    if s.object(slot).zone() != to {
        s.board().place(slot, to).unwrap();
    }
    slot
}

pub(crate) fn put_token_stack(
    t: &GameTable,
    s: &mut State<Large>,
    owner: Seat,
    token_name: &str,
    count: u64,
) -> LargeSlot {
    let slot = LargeSlot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .expect("free pool slot");
    let token_ix: LargeCardIx = t.index_named(token_name).expect("token in GameTable");
    s.make_token_stack(t, slot, owner, Copiable::of_card(token_ix), count)
        .unwrap();
    s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    s.board().set_sick(slot, false);
    rederive(s, t).unwrap();
    slot
}

pub(crate) fn total_by_name(t: &GameTable, s: &State<Large>, name: &str) -> u64 {
    s.battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.definition_name(t, slot) == name)
        .map(|slot| s.multiplicity(slot))
        .sum()
}

fn slots_by_name(t: &GameTable, s: &State<Large>, name: &str) -> usize {
    s.battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.definition_name(t, slot) == name)
        .count()
}

fn advance_to_main(t: &GameTable, s: &mut State<Large>, who: Seat) {
    let mut x = Scratch::new();
    loop {
        match next(s, t, &mut x, &mut Replay) {
            Step::Decide(d)
                if d.kind == DecisionKind::Priority
                    && d.player == who
                    && s.turn().active() == who
                    && s.turn().step() == TurnStep::PrecombatMain
                    && s.stack().is_empty()
                    && s.triggers().is_empty()
                    && s.player(who).lands_played() == 0 =>
            {
                break;
            }
            Step::Decide(_) => apply(s, t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("unexpected game over advancing to main: {o:?}"),
        }
    }
}

#[test]
fn real_scute_swarm_doubles_to_one_million_across_20_landfalls() {
    let (t, mut s) = large_game(
        &[(1, names::SCUTE_SWARM), (80, names::FOREST)],
        &[(80, names::PLAINS)],
    );
    let p0 = Seat::P0;
    put_card(&t, &mut s, p0, names::SCUTE_SWARM, Zone::Battlefield);
    for _ in 0..5 {
        put_card(&t, &mut s, p0, names::FOREST, Zone::Battlefield);
    }

    for landfall in 1..=20u32 {
        advance_to_main(&t, &mut s, p0);
        let land = put_card(&t, &mut s, p0, names::FOREST, Zone::Hand);
        let d = decide(&t, &mut s);
        choose(&t, &mut s, &d, |opt| opt == Opt::PlayLand(land));
        resolve_stack(&t, &mut s);

        let expected = 1u64 << landfall;
        assert_eq!(total_by_name(&t, &s, names::SCUTE_SWARM), expected);
        if landfall < 20 {
            let turn_num = s.turn().number();
            let mut x = Scratch::new();
            while s.turn().number() == turn_num {
                match next(&mut s, &t, &mut x, &mut Replay) {
                    Step::Decide(_) => apply(&mut s, &t, &mut x, &mut Replay, Choice(0)),
                    Step::Over(o) => panic!("unexpected game over: {o:?}"),
                }
            }
        }
    }

    assert_eq!(total_by_name(&t, &s, names::SCUTE_SWARM), 1_048_576);
    assert!(slots_by_name(&t, &s, names::SCUTE_SWARM) <= 45);
}

#[test]
fn real_scute_swarm_and_soul_warden_batch_resolve_one_million_life() {
    let (t, mut s) = large_game(
        &[
            (1, names::SCUTE_SWARM),
            (1, names::SOUL_WARDEN),
            (20, names::FOREST),
        ],
        &[(20, names::PLAINS)],
    );
    let p0 = Seat::P0;
    put_card(&t, &mut s, p0, names::SOUL_WARDEN, Zone::Battlefield);
    put_token_stack(&t, &mut s, p0, names::SCUTE_SWARM, 1_048_576);
    for _ in 0..5 {
        put_card(&t, &mut s, p0, names::FOREST, Zone::Battlefield);
    }

    let land = put_card(&t, &mut s, p0, names::FOREST, Zone::Hand);
    let d = decide(&t, &mut s);
    choose(&t, &mut s, &d, |opt| opt == Opt::PlayLand(land));
    resolve_stack(&t, &mut s);

    assert_eq!(total_by_name(&t, &s, names::SCUTE_SWARM), 2_097_152);
    assert_eq!(s.player(p0).life(), 20 + 1_048_576);
}

#[test]
fn real_monastery_mentor_prowess_scales_per_monk_and_stifle_splits_one() {
    let (t, mut s) = large_game(
        &[
            (1, names::MONASTERY_MENTOR),
            (1, names::LIGHTNING_BOLT),
            (1, names::STIFLE),
            (10, names::MOUNTAIN),
            (10, names::ISLAND),
        ],
        &[(20, names::PLAINS)],
    );
    let p0 = Seat::P0;
    let monks = put_token_stack(&t, &mut s, p0, "Monk Token", 1_000_000);
    let bolt = put_card(&t, &mut s, p0, names::LIGHTNING_BOLT, Zone::Hand);
    let stifle = put_card(&t, &mut s, p0, names::STIFLE, Zone::Hand);
    put_card(&t, &mut s, p0, names::MOUNTAIN, Zone::Battlefield);
    put_card(&t, &mut s, p0, names::ISLAND, Zone::Battlefield);

    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == bolt),
    );
    let d = decide(&t, &mut s);
    assert_eq!(d.kind, DecisionKind::Target);
    choose(&t, &mut s, &d, |opt| opt == Opt::Player(Seat::P1));

    // Prowess batch on stack with count == 1_000_000 above Lightning Bolt.
    let d = decide(&t, &mut s);
    assert_eq!(s.stack().len(), 2);
    assert_eq!(s.stack()[1].batch.count(), 1_000_000);
    assert!(s.stack()[1].batch.per_member());

    // Counter 1 prowess trigger with Stifle, splitting 1 Monk cleanly.
    // Because P1 has no responses, Stifle (targeting Ability(1)), the remaining 999,999
    // Bolt-prowess triggers, Stifle's own 1,000,000 prowess triggers, and Bolt all resolve.
    // 999,999 Monks get +2/+2 (3/3) and the 1 Stifled Monk gets +1/+1 (2/2).
    if s.stack().len() == 2 {
        choose(
            &t,
            &mut s,
            &d,
            |opt| matches!(opt, Opt::Cast { slot, .. } if slot == stifle),
        );
    }

    resolve_stack(&t, &mut s);

    assert_eq!(total_by_name(&t, &s, "Monk Token"), 1_000_000);
    let mut pumped_twice = 0u64;
    let mut pumped_once = 0u64;
    for &slot in s.battlefield() {
        if s.definition_name(&t, slot) == "Monk Token" {
            let pt = (s.power(&t, slot), s.toughness(&t, slot));
            if pt == (3, 3) {
                pumped_twice += s.multiplicity(slot);
            } else if pt == (2, 2) {
                pumped_once += s.multiplicity(slot);
            } else {
                panic!("unexpected Monk P/T: {pt:?}");
            }
        }
    }
    assert_eq!(pumped_twice, 999_999);
    assert_eq!(pumped_once, 1);
    assert!(s.multiplicity(monks) == 999_999 || s.multiplicity(monks) == 1);
}

#[test]
fn real_partial_operations_on_one_million_token_stack_and_legend_rule() {
    let (t, mut s, damn, blocker) = partial_bolt_and_altar();
    partial_combat_and_damn(&t, &mut s, damn, blocker);
    legendary_token_stack_sba();
}

fn partial_bolt_and_altar() -> (GameTable, State<Large>, LargeSlot, LargeSlot) {
    let (t, mut s) = large_game(
        &[
            (1, names::MONASTERY_MENTOR),
            (1, names::LIGHTNING_BOLT),
            (1, names::PHYREXIAN_ALTAR),
            (1, names::DAMN),
            (10, names::MOUNTAIN),
            (10, names::PLAINS),
        ],
        &[(1, names::SOUL_WARDEN), (20, names::PLAINS)],
    );
    let (p0, p1) = (Seat::P0, Seat::P1);
    let monks = put_token_stack(&t, &mut s, p0, "Monk Token", 1_000_000);
    let bolt = put_card(&t, &mut s, p0, names::LIGHTNING_BOLT, Zone::Hand);
    let altar = put_card(&t, &mut s, p0, names::PHYREXIAN_ALTAR, Zone::Battlefield);
    let damn = put_card(&t, &mut s, p0, names::DAMN, Zone::Hand);
    let blocker = put_card(&t, &mut s, p1, names::SOUL_WARDEN, Zone::Battlefield);
    put_card(&t, &mut s, p0, names::MOUNTAIN, Zone::Battlefield);
    for _ in 0..4 {
        put_card(&t, &mut s, p0, names::PLAINS, Zone::Battlefield);
    }

    // 1. Lightning Bolt kills 1 Monk -> 999,999 left.
    //    Bolt also triggers Prowess on the surviving Monks, making them 2/2 this turn.
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == bolt),
    );
    let d = decide(&t, &mut s);
    choose(&t, &mut s, &d, |opt| opt == Opt::Object(monks));
    resolve_stack(&t, &mut s);
    assert_eq!(total_by_name(&t, &s, "Monk Token"), 999_999);

    // 2. Sacrifice 3 Monks to Phyrexian Altar -> 999,996 left.
    for _ in 0..3 {
        let d = decide(&t, &mut s);
        choose(
            &t,
            &mut s,
            &d,
            |opt| matches!(opt, Opt::Activate { slot, .. } if slot == altar),
        );
        let mut x = Scratch::new();
        loop {
            match next(&mut s, &t, &mut x, &mut Replay) {
                    Step::Decide(d) if d.kind == DecisionKind::Priority => break,
                    Step::Decide(d) => {
                        if let Some(idx) = options(&d).position(|opt| {
                            matches!(opt, Opt::Object(slot) if s.definition_name(&t, slot) == "Monk Token")
                        }) {
                            apply(&mut s, &t, &mut x, &mut Replay, Choice(idx as u16));
                        } else {
                            apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                        }
                    }
                    Step::Over(o) => panic!("unexpected game over: {o:?}"),
                }
        }
    }
    assert_eq!(total_by_name(&t, &s, "Monk Token"), 999_996);
    (t, s, damn, blocker)
}

fn partial_combat_and_damn(
    t: &GameTable,
    s: &mut State<Large>,
    damn: LargeSlot,
    blocker: LargeSlot,
) {
    let (p0, p1) = (Seat::P0, Seat::P1);
    // 3. Give P1 2,000,000 life so combat doesn't end the game (999,995 unblocked 2/2 Monks
    //    deal 1,999,990 damage), attack with all 999,996, P1 blocks 1.
    s.board().set_life(p1, 2_000_000);
    let mut x = Scratch::new();
    let d = loop {
        match next(s, t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Attacker => break d,
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                let pass = options(&d).position(|o| matches!(o, Opt::Pass)).unwrap();
                apply(s, t, &mut x, &mut Replay, Choice(pass as u16));
            }
            Step::Decide(_) => apply(s, t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    };
    choose(t, s, &d, |opt| matches!(opt, Opt::AttackAll(_)));
    let mut x = Scratch::new();
    let d = loop {
        match next(s, t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Attacker => {
                if let Some(done) = options(&d).position(|o| matches!(o, Opt::Done)) {
                    apply(s, t, &mut x, &mut Replay, Choice(done as u16));
                } else {
                    apply(s, t, &mut x, &mut Replay, Choice(0));
                }
            }
            Step::Decide(d) if d.kind == DecisionKind::Blocker => break d,
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                let pass = options(&d).position(|o| matches!(o, Opt::Pass)).unwrap();
                apply(s, t, &mut x, &mut Replay, Choice(pass as u16));
            }
            Step::Decide(_) => apply(s, t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    };
    assert_eq!(d.kind, DecisionKind::Blocker);
    choose(t, s, &d, |opt| opt == Opt::Block(blocker));
    let mut x = Scratch::new();
    loop {
        match next(s, t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::BlockTarget => {
                apply(s, t, &mut x, &mut Replay, Choice(0));
            }
            Step::Decide(d) if d.kind == DecisionKind::Blocker => {
                if let Some(done) = options(&d).position(|o| matches!(o, Opt::Done)) {
                    apply(s, t, &mut x, &mut Replay, Choice(done as u16));
                } else {
                    apply(s, t, &mut x, &mut Replay, Choice(0));
                }
                break;
            }
            Step::Decide(_) => break,
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }

    // Advance to PostcombatMain and verify 999,995 unblocked 2/2 Monks dealt 1,999,990 damage.
    let mut x = Scratch::new();
    loop {
        if s.turn().active() == p0
            && s.turn().step() == TurnStep::PostcombatMain
            && s.stack().is_empty()
            && s.triggers().is_empty()
        {
            break;
        }
        match next(s, t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                if s.turn().active() == p0
                    && s.turn().step() == TurnStep::PostcombatMain
                    && s.stack().is_empty()
                    && s.triggers().is_empty()
                {
                    break;
                }
                let pass = options(&d).position(|o| matches!(o, Opt::Pass)).unwrap();
                apply(s, t, &mut x, &mut Replay, Choice(pass as u16));
            }
            Step::Decide(_) => apply(s, t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
    assert_eq!(s.player(p1).life(), 2_000_000 - 2 * 999_995);

    // 4. Cast Damn (Overload {2}{W}{W}) to destroy all remaining Monks in O(1).
    let d = decide(t, s);
    choose(
        t,
        s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, how } if slot == damn && how.costs() != Castings::NONE),
    );
    resolve_stack(t, s);
    assert_eq!(total_by_name(t, s, "Monk Token"), 0);
}

fn legendary_token_stack_sba() {
    // Legend rule on 1,000,000 legendary Marit Lage tokens leaves 1 and bins 999,999 in 1 move.
    let (t, mut s) = large_game(
        &[(1, names::DARK_DEPTHS), (20, names::PLAINS)],
        &[(20, names::PLAINS)],
    );
    let p0 = Seat::P0;
    let stack = put_token_stack(&t, &mut s, p0, "Marit Lage", 1_000_000);
    let mut x = Scratch::new();
    x.events = Sink::recording();
    match next(&mut s, &t, &mut x, &mut Replay) {
        Step::Decide(d) => {
            assert!(matches!(
                d.kind,
                DecisionKind::Priority | DecisionKind::Attacker
            ));
        }
        Step::Over(o) => panic!("unexpected game over: {o:?}"),
    }
    let gy_moves = x
        .events
        .events()
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::ZoneChange {
                    to: Zone::Graveyard,
                    ..
                }
            )
        })
        .count();
    assert_eq!(total_by_name(&t, &s, "Marit Lage"), 1);
    assert_eq!(s.multiplicity(stack), 1);
    assert_eq!(gy_moves, 1);
    assert_eq!(s.in_zone(Zone::Graveyard), Bitboard::EMPTY);
}

/// A stack of Powerstone tokens is as much mana as it has tokens, for a cost that is not a
/// nonartifact spell's ([CR 111.10h](https://yawgatog.com/resources/magic-rules/#R11110h)).
#[test]
fn a_stack_of_powerstone_tokens_makes_one_mana_for_each_token() {
    let (t, mut s) = large_game(
        &[(1, names::STERN_LESSON), (40, names::ISLAND)],
        &[(40, names::PLAINS)],
    );
    put_token_stack(&t, &mut s, Seat::P0, "Powerstone Token", 3);
    check_references(&s, &t).expect("the funds agree with the reference");
}

#[test]
fn real_64_bit_quantities_exceed_32_bit_bounds_across_life_counters_pt_and_mana() {
    let (t, mut s) = large_game(
        &[
            (1, names::ENDLESS_ONE),
            (1, names::SOUL_WARDEN),
            (20, names::SWAMP),
        ],
        &[(20, names::PLAINS)],
    );
    let p0 = Seat::P0;

    // Life > i32::MAX
    let life_over_i32 = i64::from(i32::MAX) + 1_000_000;
    s.board().set_life(p0, life_over_i32);
    assert_eq!(s.player(p0).life(), life_over_i32);

    // Mana > u32::MAX
    let count_over_u32 = u64::from(u32::MAX) + 500_000;
    s.add_mana(p0, None, ManaColor::Black, count_over_u32)
        .unwrap();
    assert_eq!(
        s.player(p0).mana().amounts()[ManaColor::Black as usize],
        count_over_u32
    );

    // Counters and P/T > u32::MAX / i32::MAX on Endless One
    let endless = put_card(&t, &mut s, p0, names::ENDLESS_ONE, Zone::Battlefield);
    s.board()
        .set_counters(endless, CounterKind::PlusOne, count_over_u32)
        .unwrap();
    rederive(&mut s, &t).unwrap();
    assert_eq!(s.counters_of(endless, CounterKind::PlusOne), count_over_u32);
    assert_eq!(s.power(&t, endless), count_over_u32 as i64);
    assert_eq!(s.toughness(&t, endless), count_over_u32 as i64);
    s.check_invariants(&t).unwrap();
}

#[test]
fn real_big_mana_production_multicolor_payment_and_x_one_million_endless_one() {
    // 1. Cabal Coffers + Mana Reflection + 500,000 Swamps pays X = 1,000,000 for Endless One in O(1).
    {
        let (t, mut s) = large_game(
            &[
                (1, names::CABAL_COFFERS),
                (1, names::MANA_REFLECTION),
                (1, names::ENDLESS_ONE),
                (20, names::SWAMP),
            ],
            &[(20, names::PLAINS)],
        );
        let p0 = Seat::P0;
        let coffers = put_card(&t, &mut s, p0, names::CABAL_COFFERS, Zone::Battlefield);
        put_card(&t, &mut s, p0, names::MANA_REFLECTION, Zone::Battlefield);
        put_token_stack(&t, &mut s, p0, names::SWAMP, 500_000);
        s.add_mana(p0, None, ManaColor::Black, 2).unwrap();

        let endless = put_card(&t, &mut s, p0, names::ENDLESS_ONE, Zone::Hand);
        let d = decide(&t, &mut s);
        choose(
            &t,
            &mut s,
            &d,
            |opt| matches!(opt, Opt::Cast { slot, .. } if slot == endless),
        );
        let d = decide(&t, &mut s);
        assert_eq!(d.kind, DecisionKind::X);
        assert!(d.candidates.len() <= 64);
        choose(&t, &mut s, &d, |opt| opt == Opt::Number(1_000_000));
        resolve_stack(&t, &mut s);

        assert_eq!(s.counters_of(endless, CounterKind::PlusOne), 1_000_000);
        assert_eq!(s.power(&t, endless), 1_000_000);
        assert!(s.object(coffers).is_tapped());
    }

    // 2. Multi-color pool payment (1,000,000 of every color) casts Monastery Mentor without solver blowup.
    {
        let (t, mut s) = large_game(
            &[(1, names::MONASTERY_MENTOR), (20, names::PLAINS)],
            &[(20, names::PLAINS)],
        );
        let p0 = Seat::P0;
        for color in [
            ManaColor::White,
            ManaColor::Blue,
            ManaColor::Black,
            ManaColor::Red,
            ManaColor::Green,
            ManaColor::Colorless,
        ] {
            s.add_mana(p0, None, color, 1_000_000).unwrap();
        }
        let mentor = put_card(&t, &mut s, p0, names::MONASTERY_MENTOR, Zone::Hand);
        let d = decide(&t, &mut s);
        choose(
            &t,
            &mut s,
            &d,
            |opt| matches!(opt, Opt::Cast { slot, .. } if slot == mentor),
        );
        resolve_stack(&t, &mut s);
        assert_eq!(total_by_name(&t, &s, names::MONASTERY_MENTOR), 1);
    }
}

#[test]
fn real_storm_ten_thousand_copies_and_non_stacked_trigger_coalescing() {
    // 1. Brain Freeze with storm 10,000 batches onto 1 StackEntry and mills library cleanly in O(1).
    {
        let (t, mut s) = large_game(
            &[(1, names::BRAIN_FREEZE), (20, names::ISLAND)],
            &[(40, names::PLAINS)],
        );
        let (p0, p1) = (Seat::P0, Seat::P1);
        let freeze = put_card(&t, &mut s, p0, names::BRAIN_FREEZE, Zone::Hand);
        s.add_mana(p0, None, ManaColor::Blue, 2).unwrap();
        s.board().set_counted(&t, p0, Count::SpellsCast, 10_000);

        let d = decide(&t, &mut s);
        choose(
            &t,
            &mut s,
            &d,
            |opt| matches!(opt, Opt::Cast { slot, .. } if slot == freeze),
        );
        let d = decide(&t, &mut s);
        choose(&t, &mut s, &d, |opt| opt == Opt::Player(p1));
        // Pass priority so the Storm trigger resolves and asks for the copies' target.
        let mut x = Scratch::new();
        let d = loop {
            match next(&mut s, &t, &mut x, &mut Replay) {
                Step::Decide(d) if d.kind == DecisionKind::Target => break d,
                Step::Decide(d) if d.kind == DecisionKind::Priority => {
                    let pass = options(&d).position(|o| matches!(o, Opt::Pass)).unwrap();
                    apply(&mut s, &t, &mut x, &mut Replay, Choice(pass as u16));
                }
                Step::Decide(_) => apply(&mut s, &t, &mut x, &mut Replay, Choice(0)),
                Step::Over(o) => panic!("unexpected game over: {o:?}"),
            }
        };
        choose(&t, &mut s, &d, |opt| opt == Opt::Player(p1));

        assert_eq!(s.stack().len(), 2);
        assert_eq!(s.stack()[1].batch.count(), 10_000);
        assert!(!s.library(p1).is_empty());
        resolve_stack(&t, &mut s);
        assert!(s.library(p1).is_empty());
        s.check_invariants(&t).unwrap();
    }

    // 2. 10,000 identical Soul Warden triggers from a non-stacked source coalesce on insert
    //    without O(T^3) blowup or Budgets::decisions_per_turn stall.
    {
        let (t, mut s) = large_game(
            &[(1, names::SOUL_WARDEN), (20, names::PLAINS)],
            &[(20, names::PLAINS)],
        );
        let p0 = Seat::P0;
        let warden = put_card(&t, &mut s, p0, names::SOUL_WARDEN, Zone::Battlefield);
        assert_eq!(s.multiplicity(warden), 1);

        let card = s.copiable(warden).record(&t).0;
        let words = s.capture_ability_words(Words::NONE).unwrap();
        let tr = PendingTrigger {
            of: AbilityRef {
                source: Some(s.object_ref(warden)),
                card,
                controller: p0.into(),
                ..AbilityRef::default()
            },
            info: TriggerInfo::default(),
            words: Some(words),
            batch: Batch::default(),
        };

        for _ in 0..10_000 {
            s.queue_trigger(tr).unwrap();
        }
        assert_eq!(s.triggers().len(), 1);
        assert_eq!(s.triggers()[0].batch.count(), 10_000);

        resolve_stack(&t, &mut s);
        assert_eq!(s.player(p0).life(), 10_020);
        s.check_invariants(&t).unwrap();
    }
}

/// A game with commanders runs every resolution as one that may ask, so a replacement of entering
/// that no Insect can meet must not have the landfall triggers of a thousand Scute Swarms resolve
/// one at a time, as they must not where a turn's decisions are budgeted.
fn scute_swarms_double_beside(replacement: &'static str) {
    let lands_and_swarm: &[(u8, &str)] = &[
        (1, names::SCUTE_SWARM),
        (1, replacement),
        (20, names::FOREST),
    ];
    let plains: &[(u8, &str)] = &[(20, names::PLAINS)];
    let leader: &[(u8, &str)] = &[(1, names::ADELINE_RESPLENDENT_CATHAR)];
    let t = GameTable::with_commanders(
        COMMANDER_FORMAT,
        &CARDS,
        &[lands_and_swarm, plains],
        &[leader, leader],
        &[],
    )
    .unwrap();
    let mut s = first_main(&t);
    let p0 = Seat::P0;
    put_card(&t, &mut s, p0, replacement, Zone::Battlefield);
    put_token_stack(&t, &mut s, p0, names::SCUTE_SWARM, 1_000);
    for _ in 0..5 {
        put_card(&t, &mut s, p0, names::FOREST, Zone::Battlefield);
    }

    let land = put_card(&t, &mut s, p0, names::FOREST, Zone::Hand);
    let d = decide(&t, &mut s);
    choose(&t, &mut s, &d, |opt| opt == Opt::PlayLand(land));
    resolve_stack(&t, &mut s);

    assert_eq!(total_by_name(&t, &s, names::SCUTE_SWARM), 2_000);
}

/// Rest in Peace says "If a card or token would be put into a graveyard from anywhere, exile it
/// instead." It replaces no permanent entering.
#[test]
fn a_graveyard_replacement_leaves_scute_swarm_triggers_batched() {
    scute_swarms_double_beside(names::REST_IN_PEACE);
}

/// Containment Priest says "If a nontoken creature would enter and it wasn't cast, exile it
/// instead." It replaces no token entering.
#[test]
fn a_nontoken_entry_replacement_leaves_scute_swarm_triggers_batched() {
    scute_swarms_double_beside(names::CONTAINMENT_PRIEST);
}

/// Each Troubling Tribbles makes a copy of itself at its controller's upkeep, so they double each
/// turn. "This creature can't block" holds of a whole stack of them, so they share slots. Each had
/// a slot of its own before, and in a seeded game they filled the 2,048 of `Large` and stalled it.
#[test]
fn troubling_tribbles_double_past_the_slots_of_a_large_game() {
    let (t, mut s) = large_game(
        &[(1, names::TROUBLING_TRIBBLES), (80, names::FOREST)],
        &[(80, names::PLAINS)],
    );
    let p0 = Seat::P0;
    put_card(&t, &mut s, p0, names::TROUBLING_TRIBBLES, Zone::Battlefield);
    let mut x = Scratch::new();
    for upkeep in 1..=16u32 {
        let turn = s.turn().number();
        while s.turn().number() < turn + 2 || s.turn().step() != TurnStep::PrecombatMain {
            match next(&mut s, &t, &mut x, &mut Replay) {
                Step::Decide(_) => apply(&mut s, &t, &mut x, &mut Replay, Choice(0)),
                Step::Over(o) => panic!("upkeep {upkeep}: {o:?} {:?}", x.capacity_stall()),
            }
        }
        assert_eq!(
            total_by_name(&t, &s, names::TROUBLING_TRIBBLES),
            1 << upkeep
        );
    }
}

#[test]
fn choosing_four_permanents_takes_four_tokens_of_a_stack() {
    let (t, mut s) = large_game(
        &[(1, names::HAPHAZARD_BOMBARDMENT), (10, names::MOUNTAIN)],
        &[(1, names::MONASTERY_MENTOR), (20, names::PLAINS)],
    );
    put_token_stack(&t, &mut s, Seat::P1, "Monk Token", 10);
    let spell = put_card(
        &t,
        &mut s,
        Seat::P0,
        names::HAPHAZARD_BOMBARDMENT,
        Zone::Hand,
    );
    for _ in 0..6 {
        let library = s.library(Seat::P0).iter().copied();
        let mountain = library
            .chain(s.hand_by_definition(Seat::P0).iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == names::MOUNTAIN)
            .expect("a Mountain to put down");
        s.board().place(mountain, Zone::Battlefield).unwrap();
    }

    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell),
    );
    resolve_stack(&t, &mut s);

    let aimed: u64 = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.counters(slot).get(CounterKind::Aim) > 0)
        .map(|slot| s.multiplicity(slot))
        .sum();
    assert_eq!(aimed, 4);
}
