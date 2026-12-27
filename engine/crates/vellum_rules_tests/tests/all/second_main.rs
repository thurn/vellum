//! "After the second main phase this turn, there's an additional combat phase followed by an
//! additional main phase. At the beginning of that combat, ...", from a spell that resolves before,
//! during or after that main phase.

use vellum_card::prelude::*;
use vellum_kernel::Number as _;
use vellum_kernel::TurnPhase;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::State;
use crate::facade::{CardTable, Choice, DecisionKind, Profile};

/// "After the second main phase this turn, there's an additional combat phase followed by an
/// additional main phase. At the beginning of that combat, you gain 1 life."
static ADDED: CardDef = card(
    "Test Second Main",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[
            Ability::spell().effect(&sequence(&[
                Effect::PhasesAfterSecondMain(&[TurnPhase::Combat, TurnPhase::Main]),
                delay(1),
            ])),
            Ability::triggered(&Trigger::beginning_of_that_combat()).effect(&gain_life(you(), 1)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ADDED]);
const DECK: &[(u8, &str)] = &[(20, LAND.name), (4, ADDED.name)];

const UPKEEP: TurnStep = TurnStep::Upkeep;
const FIRST: TurnStep = TurnStep::PrecombatMain;
const COMBAT: TurnStep = TurnStep::BeginningOfCombat;
const SECOND: TurnStep = TurnStep::PostcombatMain;

/// Plays a turn from `start` to its end step with no attacks, casting the spell once for each entry
/// of `casts`: during the upkeep, main phase or beginning of combat at that place among those played.
/// Returns them, each with the life gained before it began. With `skipped`, the turn's first combat
/// phase leaves its plan before anything is cast.
fn play(mine: bool, start: TurnStep, casts: &[usize], skipped: bool) -> Vec<(TurnStep, i64)> {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let active = if mine { g.me } else { g.them };
    g.at(active, start);
    // The game planned its turn as it began, so the plan has to follow the jump to `start`.
    g.s.plan_from_current_step(&g.t).unwrap();
    if skipped {
        assert!(g.s.remove_phase(TurnPhase::Combat).is_some());
    }
    let mut casts = casts.iter().peekable();
    let mut played = Vec::new();
    let mut last = None;
    for _ in 0..1000 {
        let d = g.current();
        let step = g.s.turn().step();
        if step == TurnStep::End {
            assert!(casts.peek().is_none(), "every spell was cast");
            return played;
        }
        if [UPKEEP, FIRST, COMBAT, SECOND].contains(&step) && last != Some(step) {
            last = Some(step);
            played.push((step, g.s.player(g.me).life().to_i64() - 20));
        }
        if let Some(&&place) = casts.peek()
            && place + 1 == played.len()
            && d.kind == DecisionKind::Priority
            && d.player == g.me
            && g.s.stack().is_empty()
        {
            casts.next();
            let spell = g.give(g.me, ADDED.name, Zone::Hand);
            g.pick(cast(spell));
        } else {
            g.choose(Choice(0));
        }
    }
    panic!("the turn never ended: {played:?}");
}

#[test]
fn the_phases_follow_the_second_main_phase_whenever_before_its_end_the_spell_resolves() {
    let after_first_main = [
        (FIRST, 0),
        (COMBAT, 0),
        (SECOND, 0),
        (COMBAT, 0),
        (SECOND, 1),
    ];
    let mut from_upkeep = vec![(UPKEEP, 0)];
    from_upkeep.extend(after_first_main);
    assert_eq!(play(true, UPKEEP, &[0], false), from_upkeep);
    for cast_at in 0..3 {
        assert_eq!(play(true, FIRST, &[cast_at], false), after_first_main);
    }
    assert_eq!(play(true, SECOND, &[0], false), after_first_main[2..]);
}

#[test]
fn the_phases_are_added_to_another_players_turn_too() {
    assert_eq!(
        play(false, FIRST, &[0], false),
        [
            (FIRST, 0),
            (COMBAT, 0),
            (SECOND, 0),
            (COMBAT, 0),
            (SECOND, 1)
        ]
    );
}

/// World at War's ruling (2010-06-15): "Multiple World at War effects are cumulative, as long as
/// they're cast early enough."
#[test]
fn two_of_the_spell_add_two_combats_and_a_third_main_phase_adds_none() {
    let twice = [
        (FIRST, 0),
        (COMBAT, 0),
        (SECOND, 0),
        (COMBAT, 0),
        (SECOND, 1),
        (COMBAT, 1),
        (SECOND, 2),
    ];
    assert_eq!(play(true, FIRST, &[0, 0], false), twice);
    assert_eq!(play(true, FIRST, &[0, 2], false), twice);
    // The added combat and the third main phase come after the second main phase has ended.
    for late in [3, 4] {
        assert_eq!(play(true, FIRST, &[0, late], false), twice[..5]);
    }
}

#[test]
fn a_skipped_first_combat_leaves_the_second_main_phase_the_second() {
    assert_eq!(
        play(true, FIRST, &[0], true),
        [(FIRST, 0), (SECOND, 0), (COMBAT, 0), (SECOND, 1)]
    );
}

#[test]
fn a_full_plan_is_unchanged_until_the_state_widens() {
    let g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mut s: State = g.s;
    s.plan_from_current_step(&g.t).unwrap();
    let phases = &[TurnPhase::Combat, TurnPhase::Main];
    let steps = |s: &State| s.later_steps(g.t.format()).collect::<Vec<_>>();
    let mut before = steps(&s);
    let mut added = 0;
    while s.insert_phases_after_second_main(phases).is_ok() {
        added += 1;
        assert!(added < 10, "the plan never fills");
        before = steps(&s);
    }
    assert!(added >= 2);
    assert_eq!(steps(&s), before);
    let mut wide = s.widen();
    let first = wide.insert_phases_after_second_main(phases).unwrap();
    assert!(first.is_some());
    assert_eq!(wide.first_step_of_added_combat(2), first);
    assert_eq!(wide.first_step_of_added_combat(1), None);
}
