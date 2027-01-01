//! "There's an additional combat phase after this phase. At the beginning of that combat, ...": a
//! delayed ability of the one combat phase its effect added.

use vellum_card::prelude::*;
use vellum_kernel::Number as _;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::{CardTable, Choice, DecisionKind, Profile};

/// "There's an additional combat phase after this phase. At the beginning of that combat, you gain
/// 1 life."
static ADDED: CardDef = card(
    "Test Added Combat",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&sequence(&[
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Main,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
                delay(1),
            ])),
            Ability::triggered(&Trigger::beginning_of_that_combat()).effect(&gain_life(you(), 1)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ADDED]);
const DECK: &[(u8, &str)] = &[(20, LAND.name), (1, ADDED.name)];

/// Casts the sorcery in the precombat main phase and plays to the end step with no attacks. With
/// `skipped`, the added combat is skipped: once the spell has resolved, the first combat still to
/// come leaves the turn's plan. Returns the life gained and how many beginnings of combat were played.
fn play(skipped: bool) -> (i64, usize) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    let sorcery = g.give(g.me, ADDED.name, Zone::Hand);
    let before = g.s.player(g.me).life().to_i64();
    g.pick(cast(sorcery));
    let mut skips = skipped;
    let mut combats = Vec::new();
    for _ in 0..1000 {
        let d = g.current();
        let step = g.s.turn().step();
        if step == TurnStep::End {
            let gained = g.s.player(g.me).life().to_i64() - before;
            return (gained, combats.len());
        }
        if skips && g.s.has_turn_plan() && g.s.stack().is_empty() {
            assert!(g.s.remove_phase(TurnPhase::Combat).is_some());
            skips = false;
        }
        let at = g.s.step_position();
        if step == TurnStep::BeginningOfCombat && !combats.contains(&at) {
            combats.push(at);
        }
        assert!(matches!(
            d.kind,
            DecisionKind::Priority | DecisionKind::Attacker
        ));
        g.choose(Choice(0));
    }
    panic!("the turn never ended");
}

#[test]
fn the_ability_triggers_at_the_added_combat_alone() {
    assert_eq!(play(false), (1, 2));
}

#[test]
fn the_ability_of_a_skipped_combat_does_not_wait_for_the_next_one() {
    assert_eq!(play(true), (0, 1));
}
